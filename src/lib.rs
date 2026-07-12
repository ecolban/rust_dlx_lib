use pyo3::prelude::*;

mod dlx;

#[pyclass]
struct DlxSolver {
    inner: dlx::DLX,
}

#[pymethods]
impl DlxSolver {
    #[new]
    #[pyo3(signature = (columns, rows, clues=None))]
    fn new(
        columns: Vec<bool>,
        rows: Vec<Vec<u8>>,
        clues: Option<Vec<usize>>,
    ) -> Self {
        let clues = clues.unwrap_or_default();
        DlxSolver {
            inner: dlx::DLX::new(columns, rows, clues),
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
