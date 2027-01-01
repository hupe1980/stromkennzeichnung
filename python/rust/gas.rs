//! The label for gas and hydrogen (§ 42d EnWG).

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyTuple;
use rust_decimal::Decimal;
use serde::Deserialize;
use stromkennzeichnung::gas as core;

use crate::{parse, refused};

/// The label of a case for gas and hydrogen as JSON text. `file` keeps line and column in messages.
#[pyfunction]
pub(crate) fn read_gas(py: Python<'_>, text: &str, file: bool) -> PyResult<GasLabel> {
    let case: core::Case = parse(text, file)?;
    GasLabel::new(py, case.label().map_err(refused)?)
}

#[derive(Deserialize)]
struct Bill {
    bill: Vec<(u64, core::Mix)>,
}

/// The mix of a bill as JSON text: {"bill": [[kwh, mix], ...]}.
#[pyfunction]
pub(crate) fn bill_gas(py: Python<'_>, text: &str) -> PyResult<Py<GasLabelMix>> {
    let Bill { bill } = parse(text, false)?;
    GasLabelMix::new(py, &core::bill(bill).map_err(refused)?)
}

/// The hydrogen blended into gas, in % of what came from gas networks.
#[pyclass(frozen, eq, get_all, module = "stromkennzeichnung")]
#[derive(PartialEq)]
pub(crate) struct BlendedHydrogen {
    /// All of it.
    percent: Decimal,
    /// Hydrogen from renewable sources.
    renewable_percent: Decimal,
    /// Low-carbon hydrogen.
    low_carbon_percent: Decimal,
}

#[pymethods]
impl BlendedHydrogen {
    fn __repr__(&self) -> String {
        format!("<BlendedHydrogen {} %>", self.percent)
    }
}

/// A source's share of a mix of gas and hydrogen, in %.
#[pyclass(frozen, eq, get_all, module = "stromkennzeichnung")]
#[derive(PartialEq)]
pub(crate) struct GasShare {
    /// The source: "renewable_gas", "other_gas", ...
    source: &'static str,
    /// The statute's German name.
    name: &'static str,
    /// What the label shows, with one decimal. The shares of a mix add up to exactly 100.
    percent: Decimal,
    /// Not rounded, to 26 decimals.
    exact: Decimal,
}

#[pymethods]
impl GasShare {
    fn __repr__(&self) -> String {
        format!("<GasShare {}: {} %>", self.source, self.percent)
    }
}

/// One mix of the label for gas and hydrogen, ready to print.
#[pyclass(frozen, eq, module = "stromkennzeichnung")]
pub(crate) struct GasLabelMix {
    inner: core::LabelMix,
    shares: Py<PyTuple>,
}

impl PartialEq for GasLabelMix {
    fn eq(&self, other: &Self) -> bool {
        self.inner == other.inner
    }
}

impl GasLabelMix {
    fn new(py: Python<'_>, mix: &core::LabelMix) -> PyResult<Py<Self>> {
        let shares = mix.shares().iter().map(|share| GasShare {
            source: share.source.key(),
            name: share.source.name(),
            percent: share.percent,
            exact: share.exact,
        });
        let shares = shares.map(|share| Py::new(py, share)).collect::<PyResult<Vec<_>>>()?;
        Py::new(py, Self { inner: mix.clone(), shares: PyTuple::new(py, shares)?.unbind() })
    }
}

#[pymethods]
impl GasLabelMix {
    /// "germany", "all_states", "product" or "bill".
    #[getter]
    fn kind(&self) -> &'static str {
        self.inner.kind().key()
    }

    /// The heading: a product's name, or the German name of the kind of mix.
    #[getter]
    fn name(&self) -> &str {
        self.inner.name()
    }

    /// The kWh it describes.
    #[getter]
    fn kwh(&self) -> u64 {
        self.inner.kwh()
    }

    /// All six shares in the statute's order, zeros included.
    #[getter]
    fn shares(&self, py: Python<'_>) -> Py<PyTuple> {
        self.shares.clone_ref(py)
    }

    /// The share of one source.
    fn share<'py>(&self, py: Python<'py>, source: &str) -> PyResult<Bound<'py, PyAny>> {
        let at = core::Source::ALL.iter().position(|known| known.key() == source).ok_or_else(|| {
            let known = core::Source::ALL.map(core::Source::key).join(", ");
            PyValueError::new_err(format!("no source {source:?}; there are {known}"))
        })?;
        self.shares.bind(py).get_item(at)
    }

    /// CO₂ in whole g/kWh.
    #[getter]
    fn co2(&self) -> Decimal {
        self.inner.co2()
    }

    /// The hydrogen blended into the gas, which must be named apart; None if there is none.
    #[getter]
    fn hydrogen(&self) -> Option<BlendedHydrogen> {
        self.inner.hydrogen().map(|hydrogen| BlendedHydrogen {
            percent: hydrogen.percent,
            renewable_percent: hydrogen.renewable_percent,
            low_carbon_percent: hydrogen.low_carbon_percent,
        })
    }

    /// The sentence that asks for the mix.
    #[getter]
    fn basis(&self) -> &'static str {
        self.inner.basis()
    }

    fn __str__(&self) -> String {
        self.inner.to_string()
    }

    fn __repr__(&self) -> String {
        format!("<GasLabelMix {}: {}>", self.kind(), self.name())
    }
}

/// A supplier's label for gas and hydrogen for a year. `print` shows it as a table.
#[pyclass(frozen, eq, module = "stromkennzeichnung")]
pub(crate) struct GasLabel {
    inner: core::Label,
    germany: Py<GasLabelMix>,
    all_states: Option<Py<GasLabelMix>>,
    products: Py<PyTuple>,
}

impl PartialEq for GasLabel {
    fn eq(&self, other: &Self) -> bool {
        self.inner == other.inner
    }
}

impl GasLabel {
    fn new(py: Python<'_>, label: core::Label) -> PyResult<Self> {
        let mix = |mix| GasLabelMix::new(py, mix);
        let products = label.products().iter().map(mix).collect::<PyResult<Vec<_>>>()?;
        Ok(Self {
            germany: mix(label.germany())?,
            all_states: label.all_states().map(mix).transpose()?,
            products: PyTuple::new(py, products)?.unbind(),
            inner: label,
        })
    }
}

#[pymethods]
impl GasLabel {
    /// The year of the deliveries.
    #[getter]
    fn year(&self) -> u16 {
        self.inner.year()
    }

    /// Where the residual mix is from.
    #[getter]
    fn source(&self) -> &str {
        self.inner.source()
    }

    /// The supplier's mix in Germany.
    #[getter]
    fn germany(&self, py: Python<'_>) -> Py<GasLabelMix> {
        self.germany.clone_ref(py)
    }

    /// The supplier's mix in all member states where it is active; None if that is Germany alone.
    #[getter]
    fn all_states(&self, py: Python<'_>) -> Option<Py<GasLabelMix>> {
        self.all_states.as_ref().map(|mix| mix.clone_ref(py))
    }

    /// The tariffs over the year, in the order given. A bill shows `bill` instead.
    #[getter]
    fn products(&self, py: Python<'_>) -> Py<PyTuple> {
        self.products.clone_ref(py)
    }

    /// kWh in Germany that guarantees of origin cover, by source.
    #[getter]
    fn guaranteed(&self) -> std::collections::BTreeMap<&'static str, u64> {
        self.inner.guaranteed().iter().map(|entry| (entry.source.key(), entry.kwh)).collect()
    }

    /// The label as JSON text, decimals as strings.
    fn to_json(&self) -> PyResult<String> {
        serde_json::to_string_pretty(&self.inner).map_err(refused)
    }

    /// The same as a dictionary.
    fn to_dict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        py.import("json")?.call_method1("loads", (self.to_json()?,))
    }

    fn __str__(&self) -> String {
        self.inner.to_string()
    }

    fn __repr__(&self) -> String {
        format!("<GasLabel {}>", self.inner.year())
    }
}
