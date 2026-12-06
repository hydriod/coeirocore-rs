"""coeirocore_rs.openjtalk のテスト。

pyopenjtalk 互換の4関数 (extract_fullcontext / create_user_dict /
set_user_dict / unset_user_dict) の基本動作を確認する。
Open JTalk の辞書が必要なため、辞書ディレクトリが解決できない環境では
モジュール全体を skip する。
"""

import os
from pathlib import Path

import pytest

from coeirocore_rs import openjtalk


def _dict_available() -> bool:
    """辞書ディレクトリが解決できるかどうかを返す。"""
    dict_dir = os.environ.get("OPEN_JTALK_DICT_DIR")
    if dict_dir:
        return Path(dict_dir).is_dir()
    # 実行ファイルと同階層に辞書があれば解決できる
    import sys

    return (Path(sys.executable).parent / "open_jtalk_dic_utf_8-1.11").is_dir()


pytestmark = pytest.mark.skipif(
    not _dict_available(), reason="Open JTalk の辞書が解決できない環境では skip する"
)


def test_extract_fullcontext():
    labels = openjtalk.extract_fullcontext("今日はいい天気ですね")
    assert isinstance(labels, list)
    assert len(labels) == 20
    assert (
        labels[0]
        == "xx^xx-sil+ky=o/A:xx+xx+xx/B:xx-xx_xx/C:xx_xx+xx/D:02+xx_xx/E:xx_xx!xx_xx-xx/F:xx_xx#xx_xx@xx_xx|xx_xx/G:3_1%0_xx_xx/H:xx_xx/I:xx-xx@xx+xx&xx-xx|xx+xx/J:3_11/K:1+3-11"
    )


def test_create_user_dict_missing_csv():
    with pytest.raises(ValueError):
        openjtalk.create_user_dict("/存在しないファイル.csv", "/tmp/out.dic")


def test_set_user_dict_missing_file():
    with pytest.raises(ValueError):
        openjtalk.set_user_dict("/存在しないファイル.dic")


def test_user_dict_roundtrip(tmp_path):
    """ユーザー辞書の作成→適用で読みが変わり、解除で元に戻ることを確認する。"""
    csv_path = tmp_path / "user.csv"
    csv_path.write_text(
        "テスト単語,1285,1285,1000,名詞,一般,*,*,*,*,テストタング,テストタング,テストタング,2/5,*\n",
        encoding="utf-8",
    )
    dict_path = tmp_path / "user.dic"
    openjtalk.create_user_dict(str(csv_path), str(dict_path))
    assert dict_path.is_file() and dict_path.stat().st_size > 0

    text = "テスト単語を確認します"
    before = openjtalk.extract_fullcontext(text)
    try:
        openjtalk.set_user_dict(str(dict_path))
        applied = openjtalk.extract_fullcontext(text)
        assert applied != before
    finally:
        openjtalk.unset_user_dict()
    assert openjtalk.extract_fullcontext(text) == before
