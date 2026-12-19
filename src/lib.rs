use pyo3::prelude::*;

mod dlx;

#[pyclass]
struct DlxSolver {
    inner: dlx::DLX,
}

#[pymethods]
impl DlxSolver {
    #[new]
    #[pyo3(signature = (rows, secondary=None, clues=None))]
    fn new(rows: Vec<Vec<u8>>, secondary: Option<Vec<usize>>, clues: Option<Vec<usize>>) -> Self {
        let secondary = secondary.unwrap_or_default();
        let clues = clues.unwrap_or_default();
        DlxSolver {
            inner: dlx::DLX::new(rows, secondary, clues),
        }
    }

    fn __iter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    fn __next__(&mut self) -> Option<Vec<usize>> {
        self.inner.solve()
    }
}

#[pymodule]
fn rust_dlx_lib(
    m: &Bound<'_, PyModule>,
) -> PyResult<()> {
    m.add_class::<DlxSolver>()?;

    Ok(())
}
