//! The `kotoshu_native` extension module: a thin cdylib over the core's
//! pyo3 surface, `kotoshu::ffi::python` — the same binding the kotoshu-rs
//! workspace's `kotoshu-python` member compiles for its conformance CI,
//! here built against the engine crate released on crates.io. No engine
//! code and no pyo3 annotations beyond this `#[pymodule]` live here (the
//! P0 MECE policy: pyo3 types stop at the core's `ffi::python` boundary).

use pyo3::prelude::*;

/// The Python surface: `VERSION`, `available()`, `Dictionary.load` /
/// `correct` / `suggest`, `KotoshuNativeError`. See `kotoshu::ffi::python`
/// for the API it exposes.
#[pymodule]
fn kotoshu_native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    kotoshu::ffi::python::register(module)
}
