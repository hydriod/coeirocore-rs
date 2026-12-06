# AGENTS.md

VOICEVOX/COEIROINK 風 TTS コアの Rust ポート。PyO3 + maturin で Python に公開する（`pyo3` 0.29、Rust edition 2024）。README は無く、このファイルが唯一のドキュメント。

## ビルドと検証

- ビルド確認: `cargo check`。Rust 側に `#[test]` は無く、`cargo test` は実行するテストが無い（リンク・コンパイル確認には使える）。`cargo fmt --check` が通る状態を保つ。
- Python テスト: `python -m pytest`（`pyproject.toml` の `testpaths = tests`）。事前に
  1. `maturin develop` で cdylib を pytest と同じインタプリタへインストール
  2. `pytest` と `numpy` をそのインタプリタへインストール（`[dependency-groups] dev` は pytest のみ。numpy が無いと `test_audio_manager.py` の import で収集自体が失敗する）
- 単一テスト: `python -m pytest tests/test_audio_manager.py -k trim` のように `-k` で絞る。
- 移植元 `coeirocore` が import できる環境では query_manager の差分比較 7 ケースが追加実行され、無い環境では skip する（skip は正常）。`tests/test_openjtalk.py` は Open JTalk 辞書が解決できない環境でモジュールごと skip する。
- `maturin develop` は呼んだ maturin ではなく解決先の Python（デフォルトでは conda 等のグローバル環境）に入る。プロジェクト `.venv` に入れるなら venv を activate するか `maturin develop -i <.venv の python>` を使う。
- クレートは `cdylib` のみ（`Cargo.toml` の `[lib]`）。単体の Rust バイナリは無い。
- CI（`.github/workflows/CI.yml`）は maturin 自動生成なので手で編集しない。再生成は `maturin generate-ci github`。タグ push で全プラットフォームの wheel をビルドする。手書きの `merge-main.yml`（release push → pytest → main マージ → version タグ）と `tag-main.yml`（main push → version タグ）は編集可。GITHUB_TOKEN の push は他の workflow を起動しないため、release→main→タグの連鎖は `merge-main.yml` 内で完結させている。

## Python API の構造

- 表面は `src/lib.rs` で組み立てる。サブモジュール 4 つ（`model`、`query_manager`、`coeiro_manager`、`openjtalk`）は各 `#[pymodule]` を `register_submodule` で手動登録する。pyclass / pyfunction を追加したら該当 `#[pymodule]` を更新し、`maturin develop` を再実行する。
- `openjtalk` の実体は `src/openjtalk.rs`（pyopenjtalk 互換の `extract_fullcontext` / `create_user_dict` / `set_user_dict` / `unset_user_dict`、実装は `openjtalk_rs::openjtalk`）。
- サブモジュールはフルネーム（`coeirocore_rs.model` 等）で `PyModule::new` し、**`sys.modules` 辞書そのもの**に set する。親への属性追加だけ、`sys.__dict__` への set では `from coeirocore_rs.model import X` が ModuleNotFoundError になる。実装は `src/lib.rs`。
- `#[pyclass(from_py_object)]` は Python オブジェクトからの `FromPyObject` 抽出を可能にする。`query2tokens_prosody` は `&Bound<'_, PyAny>` を受け、`accent_phrases` / `accentPhrases` の両方を見るので pydantic 型も受け付ける（`src/query_manager.rs`）。
- pyclass のフィールドは Rust 側 snake_case、Python 側 camelCase で、`#[pyo3(get, set, name = "...")]` で対応する（`src/model.rs` の `speedScale` 等）。片方だけ盲目的にリネームしない。Python 側のコンストラクタ形は `tests/helpers.py` 参照。
- numpy は `numpy` クレートで往復する（音声は `PyArray1<f32>`、トークン ID は `PyArray1<i64>` をそのまま返す）。

## 実行時 / データレイアウトの落とし穴

- `MetaManager`（`src/coeiro_manager/meta_manager.rs`）は実行時 CWD 基準で `./speaker_info/*/` を**1階層だけ**走査し、各ディレクトリの `metas.json` と `model/<style_id>/*.pth` + `config.yaml` を期待する。`speaker_info/` を含むディレクトリから実行する必要がある（テストは `monkeypatch.chdir(tmp_path)` で分離）。
- `metas.json` は `serde(rename_all = "camelCase")` で読む（`speaker_info.rs`）。パース失敗・UUID 重複・モデル欠落は stderr 警告でスキップするが、対象話者ディレクトリに `metas.json` が無いと `PyOSError` になる。
- `MetaManager.get_metas_dict()` の出力キーは入力と異なり、トップレベルが `name` / `speaker_uuid` / `version` / `styles`、`styles[]` が `id` / `name`。

## espnet-burn / 後処理（Python 元実装との差異）

- `espnet-burn`（git: hydriod/espnet-burn v0.3、ブランチ指定なし、lib 名 `espnet_burn`）の `tts::inference::Text2Speech` を `burn::backend::flex::Flex`（CPU のみ）で使う。`use_gpu=True` は未対応でエラー。OpenJTalk 本体は別クレート `openjtalk-rs` v0.1 で、辞書は `OPEN_JTALK_DICT_DIR`（または実行ファイル同階）に無ければ初回使用時に自動ダウンロードされる（`openjtalk-rs` の `dict.rs`）。
- `AudioManager` の後処理は Python 元実装（librosa / pyworld / resampy）を近似している: `trim` はフレーム RMS 基準、`pitch_intonation` は `rsworld`（WORLD C ライブラリ）、`resampling` は `rubato` の同期 FFT。`tests/test_audio_manager.py` は近似前提の緩い検証。
- synthesis / `EspnetModel` はモデルファイル（`.pth` + `config.yaml`）が必要でテスト対象外。モデルがある環境でのみ手動 E2E。

## 規約

- コミットメッセージ・識別子近くのコメント・Python から見えるエラー文字列は日本語（ベンダード／派生コード内も同様）。
- `#[pyclass(from_py_object)]` には `Clone` と `Debug` 実装が必要。多くは `#[derive(Debug, Clone)]`、`EspnetModel` は非 Debug フィールドがあるため `Debug` を手実装している。
