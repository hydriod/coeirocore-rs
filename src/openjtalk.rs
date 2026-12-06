use std::path::Path;

use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;

/// pyopenjtalk の `extract_fullcontext` 相当。
/// テキストからフルコンテキストラベルのリストを返す。
/// pyopenjtalk は常時 `njd_set_unvoiced_vowel` を適用するため、
/// openjtalk 側の `use_unvoiced_vowel` は false を渡す（false 指定が
/// pyopenjtalk の挙動と等価。openjtalk-rs 側の定義を参照）。
#[pyfunction]
fn extract_fullcontext(text: String) -> PyResult<Vec<String>> {
    openjtalk_rs::openjtalk::run_frontend(&text, false).map_err(|e| {
        PyRuntimeError::new_err(format!("フルコンテキストラベルの抽出に失敗しました: {e}"))
    })
}

/// pyopenjtalk の `create_user_dict` 相当。
/// ユーザー辞書の CSV をコンパイルして辞書ファイルを生成する。
#[pyfunction]
fn create_user_dict(csv_path: String, dict_path: String) -> PyResult<()> {
    if !Path::new(&csv_path).exists() {
        return Err(PyValueError::new_err(format!(
            "ファイルが存在しません: {csv_path}"
        )));
    }
    openjtalk_rs::openjtalk::mecab_dict_index(Path::new(&csv_path), Path::new(&dict_path))
        .map_err(|e| PyRuntimeError::new_err(format!("ユーザー辞書の作成に失敗しました: {e}")))
}

/// pyopenjtalk の `set_user_dict` 相当。
/// コンパイル済みユーザー辞書を適用する。
#[pyfunction]
fn set_user_dict(dict_path: String) -> PyResult<()> {
    if !Path::new(&dict_path).exists() {
        return Err(PyValueError::new_err(format!(
            "ファイルが存在しません: {dict_path}"
        )));
    }
    openjtalk_rs::openjtalk::set_user_dict(Path::new(&dict_path))
        .map_err(|e| PyRuntimeError::new_err(format!("ユーザー辞書の適用に失敗しました: {e}")))
}

/// pyopenjtalk の `unset_user_dict` 相当。
/// ユーザー辞書の適用を解除する。
#[pyfunction]
fn unset_user_dict() -> PyResult<()> {
    openjtalk_rs::openjtalk::unset_user_dict()
        .map_err(|e| PyRuntimeError::new_err(format!("ユーザー辞書の解除に失敗しました: {e}")))
}

#[pymodule]
pub fn openjtalk(py: Python, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(extract_fullcontext, py)?)?;
    m.add_function(wrap_pyfunction!(create_user_dict, py)?)?;
    m.add_function(wrap_pyfunction!(set_user_dict, py)?)?;
    m.add_function(wrap_pyfunction!(unset_user_dict, py)?)?;

    Ok(())
}
