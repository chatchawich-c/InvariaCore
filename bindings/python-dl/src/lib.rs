use invariacore_dl::{
    DimInvariantNet as CoreDimNet, SheafGuard as CoreSheafGuard,
    SpectralObserverNet as CoreSpectralNet,
};
use pyo3::prelude::*;

#[pyclass(name = "SheafGuard")]
pub struct PySheafGuard {
    inner: CoreSheafGuard,
}

#[pymethods]
impl PySheafGuard {
    #[new]
    fn new(edges: Vec<(usize, usize)>) -> Self {
        Self {
            inner: CoreSheafGuard::new(edges),
        }
    }

    #[pyo3(signature = (samples, epochs=30, lr=0.02, adversarial_game=true))]
    fn fit(
        &mut self,
        py: Python<'_>,
        samples: Vec<Vec<f64>>,
        epochs: usize,
        lr: f64,
        adversarial_game: bool,
    ) {
        py.allow_threads(|| self.inner.fit(&samples, epochs, lr, adversarial_game));
    }

    fn energy(&self, x: Vec<f64>) -> f64 {
        self.inner.energy(&x)
    }

    fn predict_anomaly(&self, x: Vec<f64>) -> bool {
        self.inner.predict_anomaly(&x)
    }

    #[getter]
    fn threshold(&self) -> f64 {
        self.inner.threshold
    }
}

#[pyclass(name = "DimInvariantNet")]
pub struct PyDimInvariantNet {
    inner: CoreDimNet,
}

#[pymethods]
impl PyDimInvariantNet {
    #[new]
    #[pyo3(signature = (n_features, n_invariants=2))]
    fn new(n_features: usize, n_invariants: usize) -> Self {
        Self {
            inner: CoreDimNet::new(n_features, n_invariants),
        }
    }

    #[pyo3(signature = (samples, epochs=30, lr=0.02, adversarial_game=true))]
    fn fit(
        &mut self,
        py: Python<'_>,
        samples: Vec<Vec<f64>>,
        epochs: usize,
        lr: f64,
        adversarial_game: bool,
    ) {
        py.allow_threads(|| self.inner.fit(&samples, epochs, lr, adversarial_game));
    }

    fn residual(&self, x: Vec<f64>) -> f64 {
        self.inner.residual(&x)
    }

    #[getter]
    fn threshold(&self) -> f64 {
        self.inner.threshold
    }
}

#[pyclass(name = "SpectralObserverNet")]
pub struct PySpectralObserverNet {
    inner: CoreSpectralNet,
}

#[pymethods]
impl PySpectralObserverNet {
    #[new]
    #[pyo3(signature = (omega=0.3, zeta=0.2))]
    fn new(omega: f64, zeta: f64) -> Self {
        Self {
            inner: CoreSpectralNet::new(omega, zeta),
        }
    }

    #[pyo3(signature = (sequences, epochs=25, lr=0.01, adversarial_game=true))]
    fn fit(
        &mut self,
        py: Python<'_>,
        sequences: Vec<Vec<f64>>,
        epochs: usize,
        lr: f64,
        adversarial_game: bool,
    ) {
        py.allow_threads(|| self.inner.fit(&sequences, epochs, lr, adversarial_game));
    }

    fn innovation_energy(&self, seq: Vec<f64>) -> f64 {
        self.inner.innovation_energy(&seq)
    }

    #[getter]
    fn threshold(&self) -> f64 {
        self.inner.threshold
    }
}

#[pymodule]
fn _invariacore_dl(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add_class::<PySheafGuard>()?;
    m.add_class::<PyDimInvariantNet>()?;
    m.add_class::<PySpectralObserverNet>()?;
    Ok(())
}
