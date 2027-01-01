//! The Python package `stromkennzeichnung`: the crate's labels over their JSON form, with `Decimal` out.

use std::collections::HashMap;

use pyo3::create_exception;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyTuple;
use rust_decimal::Decimal;
use stromkennzeichnung as core;
use stromkennzeichnung::{Case, MixKind};

mod gas;

create_exception!(
    stromkennzeichnung,
    LabelError,
    PyValueError,
    "Why there is no label: the message names the delivery, the figure and the amount."
);

fn refused(error: impl std::fmt::Display) -> PyErr {
    LabelError::new_err(error.to_string())
}

/// The label of a case as JSON text. `file` keeps line and column in messages.
#[pyfunction]
fn read(py: Python<'_>, text: &str, file: bool) -> PyResult<Label> {
    let case: Case = parse(text, file)?;
    Label::new(py, case.label().map_err(refused)?)
}

/// What a JSON text says, or the place of the mistake in it.
fn parse<T: serde::de::DeserializeOwned>(text: &str, file: bool) -> PyResult<T> {
    let mut json = serde_json::Deserializer::from_str(text);
    let value: Result<T, _> = serde_path_to_error::deserialize(&mut json);
    let value = value.map_err(|error| {
        let (path, error) = (error.path().to_string(), error.into_inner());
        let mut message = error.to_string();
        if !file {
            // The caller passed a dictionary and never sees this text.
            let place = format!(" at line {} column {}", error.line(), error.column());
            message = message.trim_end_matches(&place).to_owned();
        }
        // "?" is a place the text breaks off before it has a name.
        let path = path.trim_end_matches(['.', '?']);
        refused(if path.is_empty() { message } else { format!("{path}: {message}") })
    })?;
    json.end().map_err(refused)?;
    Ok(value)
}

/// A source's share of a mix, in %.
#[pyclass(frozen, eq, get_all, module = "stromkennzeichnung")]
#[derive(PartialEq)]
struct Share {
    /// The source: "coal", "eeg", ...
    source: &'static str,
    /// The statute's German name.
    name: &'static str,
    /// What the label shows, with one decimal. The shares of a mix add up to exactly 100.
    percent: Decimal,
    /// Not rounded, to 26 decimals.
    exact: Decimal,
}

#[pymethods]
impl Share {
    fn __repr__(&self) -> String {
        format!("<Share {}: {} %>", self.source, self.percent)
    }
}

/// A country's share of the cancelled guarantees of origin.
#[pyclass(frozen, eq, get_all, module = "stromkennzeichnung")]
#[derive(PartialEq)]
struct CountryShare {
    /// Two letters: "NO".
    country: String,
    /// What the label shows, in % with one decimal.
    percent: Decimal,
}

#[pymethods]
impl CountryShare {
    fn __repr__(&self) -> String {
        format!("<CountryShare {}: {} %>", self.country, self.percent)
    }
}

/// One mix of a label, ready to print.
#[pyclass(frozen, eq, module = "stromkennzeichnung")]
struct LabelMix {
    inner: core::LabelMix,
    shares: Py<PyTuple>,
    countries: Py<PyTuple>,
}

impl PartialEq for LabelMix {
    fn eq(&self, other: &Self) -> bool {
        self.inner == other.inner
    }
}

impl LabelMix {
    fn new(py: Python<'_>, mix: &core::LabelMix) -> PyResult<Py<Self>> {
        let shares = mix.shares().iter().map(|share| Share {
            source: share.source.key(),
            name: share.source.name(),
            percent: share.percent,
            exact: share.exact,
        });
        let shares = shares.map(|share| Py::new(py, share)).collect::<PyResult<Vec<_>>>()?;
        let countries = mix
            .countries()
            .iter()
            .map(|share| CountryShare { country: share.country.to_string(), percent: share.percent });
        let countries = countries.map(|share| Py::new(py, share)).collect::<PyResult<Vec<_>>>()?;
        let (shares, countries) = (PyTuple::new(py, shares)?.unbind(), PyTuple::new(py, countries)?.unbind());
        Py::new(py, Self { inner: mix.clone(), shares, countries })
    }
}

#[pymethods]
impl LabelMix {
    /// "total", "sales", "product", "remaining", "tenants", "german" or "unknown".
    #[getter]
    fn kind(&self) -> &'static str {
        match self.inner.kind() {
            MixKind::Total => "total",
            MixKind::Sales => "sales",
            MixKind::Product => "product",
            MixKind::Remaining => "remaining",
            MixKind::Tenants => "tenants",
            MixKind::German => "german",
            MixKind::Unknown => "unknown",
        }
    }

    /// The heading: a product's name, or the German name of the kind of mix.
    #[getter]
    fn name(&self) -> &str {
        self.inner.name()
    }

    /// The product it describes, or that a building is supplied from.
    #[getter]
    fn product(&self) -> Option<&str> {
        self.inner.product()
    }

    /// The kWh it describes; None for the German average.
    #[getter]
    fn kwh(&self) -> Option<u64> {
        self.inner.kwh()
    }

    /// The shares in the statute's order, zeros included.
    #[getter]
    fn shares(&self, py: Python<'_>) -> Py<PyTuple> {
        self.shares.clone_ref(py)
    }

    /// The share of one source, or None if the mix cannot have it.
    fn share<'py>(&self, py: Python<'py>, source: &str) -> PyResult<Option<Bound<'py, PyAny>>> {
        if !core::Source::ALL.iter().any(|known| known.key() == source) {
            let known = core::Source::ALL.map(core::Source::key).join(", ");
            return Err(PyValueError::new_err(format!("no source {source:?}; there are {known}")));
        }
        let at = self.inner.shares().iter().position(|share| share.source.key() == source);
        at.map(|i| self.shares.bind(py).get_item(i)).transpose()
    }

    /// CO₂ in whole g/kWh.
    #[getter]
    fn co2(&self) -> Decimal {
        self.inner.co2()
    }

    /// Radioactive waste in g/kWh, four decimals.
    #[getter]
    fn waste(&self) -> Decimal {
        self.inner.waste()
    }

    /// The countries of the cancelled guarantees of origin; must be printed (§ 42 Abs. 1 Nr. 3 EnWG).
    #[getter]
    fn countries(&self, py: Python<'_>) -> Py<PyTuple> {
        self.countries.clone_ref(py)
    }

    /// The paragraph that asks for the mix.
    #[getter]
    fn basis(&self) -> &'static str {
        self.inner.basis()
    }

    fn __repr__(&self) -> String {
        format!("<LabelMix {}: {}>", self.kind(), self.name())
    }
}

/// The figures for the register of guarantees of origin at the UBA (§ 30 Abs. 5 HkRNDV).
#[pyclass(frozen, eq, get_all, module = "stromkennzeichnung")]
#[derive(PartialEq)]
struct Register {
    /// The year of the deliveries.
    year: u16,
    /// Renewables with guarantees of origin in the total mix as the label shows them, in %.
    renewable_percent: Decimal,
    /// kWh delivered to end customers.
    delivered_kwh: u64,
    /// kWh of renewables with cancelled guarantees.
    guaranteed_kwh: u64,
}

#[pymethods]
impl Register {
    fn __repr__(&self) -> String {
        format!(
            "<Register {}: {} %, {} kWh, {} kWh>",
            self.year, self.renewable_percent, self.delivered_kwh, self.guaranteed_kwh
        )
    }
}

/// A supplier's electricity label for a year. `print` shows it as a table.
#[pyclass(frozen, eq, module = "stromkennzeichnung")]
struct Label {
    inner: core::Label,
    total: Py<LabelMix>,
    sales: Option<Py<LabelMix>>,
    products: Py<PyTuple>,
    by_name: HashMap<String, Py<LabelMix>>,
    remaining: Option<Py<LabelMix>>,
    german: Py<LabelMix>,
    unknown: Option<Py<LabelMix>>,
}

impl PartialEq for Label {
    fn eq(&self, other: &Self) -> bool {
        self.inner == other.inner
    }
}

impl Label {
    fn new(py: Python<'_>, label: core::Label) -> PyResult<Self> {
        let mix = |mix| LabelMix::new(py, mix);
        let products = label.products().iter().map(mix).collect::<PyResult<Vec<_>>>()?;
        let by_name = label.products().iter().zip(&products);
        let by_name = by_name.map(|(mix, object)| (mix.name().to_owned(), object.clone_ref(py))).collect();
        Ok(Self {
            total: mix(label.total())?,
            sales: label.sales().map(mix).transpose()?,
            products: PyTuple::new(py, products)?.unbind(),
            by_name,
            remaining: label.remaining().map(mix).transpose()?,
            german: mix(label.german())?,
            unknown: label.unknown().map(mix).transpose()?,
            inner: label,
        })
    }
}

#[pymethods]
impl Label {
    /// The year of the deliveries.
    #[getter]
    fn year(&self) -> u16 {
        self.inner.year()
    }

    /// Where the reference figures are from.
    #[getter]
    fn source(&self) -> &str {
        self.inner.source()
    }

    /// Everything delivered, without the EEG-supported share.
    #[getter]
    fn total(&self, py: Python<'_>) -> Py<LabelMix> {
        self.total.clone_ref(py)
    }

    /// Everything delivered, with the EEG-supported share; None if products differ.
    #[getter]
    fn sales(&self, py: Python<'_>) -> Option<Py<LabelMix>> {
        self.sales.as_ref().map(|mix| mix.clone_ref(py))
    }

    /// The products in the order given; empty if none differs.
    #[getter]
    fn products(&self, py: Python<'_>) -> Py<PyTuple> {
        self.products.clone_ref(py)
    }

    /// One product, or None if there is none of its own mix by that name.
    fn product(&self, py: Python<'_>, name: &str) -> Option<Py<LabelMix>> {
        self.by_name.get(name).map(|mix| mix.clone_ref(py))
    }

    /// What is left when all products are taken out; None if none differs or nothing is left.
    #[getter]
    fn remaining(&self, py: Python<'_>) -> Option<Py<LabelMix>> {
        self.remaining.as_ref().map(|mix| mix.clone_ref(py))
    }

    /// The average of the generation in Germany.
    #[getter]
    fn german(&self, py: Python<'_>) -> Py<LabelMix> {
        self.german.clone_ref(py)
    }

    /// The mix that electricity of unknown origin was counted with, with its kWh, or None.
    #[getter]
    fn unknown(&self, py: Python<'_>) -> Option<Py<LabelMix>> {
        self.unknown.as_ref().map(|mix| mix.clone_ref(py))
    }

    /// The figures for the register of guarantees of origin.
    #[getter]
    fn register(&self) -> Register {
        let register = self.inner.register();
        Register {
            year: register.year,
            renewable_percent: register.renewable_percent,
            delivered_kwh: register.delivered_kwh,
            guaranteed_kwh: register.guaranteed_kwh,
        }
    }

    /// The mixes a customer's bill shows, for the products bought: none, one, or several.
    #[pyo3(signature = (*products))]
    fn bill(&self, py: Python<'_>, products: Vec<String>) -> PyResult<Vec<Py<LabelMix>>> {
        let products: Vec<&str> = products.iter().map(String::as_str).collect();
        let mixes = self.inner.bill(&products).map_err(refused)?;
        let object = |mix: &core::LabelMix| match mix.kind() {
            MixKind::Total => Some(&self.total),
            MixKind::Sales => self.sales.as_ref(),
            MixKind::Product => self.by_name.get(mix.name()),
            MixKind::Remaining => self.remaining.as_ref(),
            MixKind::Unknown => self.unknown.as_ref(),
            _ => Some(&self.german),
        };
        Ok(mixes.into_iter().filter_map(object).map(|mix| mix.clone_ref(py)).collect())
    }

    /// The mix of a building with tenant electricity (§ 42a Abs. 5 EnWG).
    #[pyo3(signature = (*, tenant_kwh, rest_kwh, product = None))]
    fn tenants(
        &self,
        py: Python<'_>,
        tenant_kwh: u64,
        rest_kwh: u64,
        product: Option<&str>,
    ) -> PyResult<Py<LabelMix>> {
        LabelMix::new(py, &self.inner.tenants(product, tenant_kwh, rest_kwh).map_err(refused)?)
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
        format!("<Label {}>", self.inner.year())
    }
}

/// The compiled part of the package.
#[pymodule]
fn _native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add(
        "__all__",
        [
            "BlendedHydrogen",
            "CountryShare",
            "GasLabel",
            "GasLabelMix",
            "GasShare",
            "Label",
            "LabelError",
            "LabelMix",
            "Register",
            "Share",
            "bill_gas",
            "read",
            "read_gas",
        ],
    )?;
    module.add("LabelError", module.py().get_type::<LabelError>())?;
    module.add_class::<Label>()?;
    module.add_class::<LabelMix>()?;
    module.add_class::<Share>()?;
    module.add_class::<CountryShare>()?;
    module.add_class::<Register>()?;
    module.add_class::<gas::GasLabel>()?;
    module.add_class::<gas::GasLabelMix>()?;
    module.add_class::<gas::GasShare>()?;
    module.add_class::<gas::BlendedHydrogen>()?;
    module.add_function(wrap_pyfunction!(gas::read_gas, module)?)?;
    module.add_function(wrap_pyfunction!(gas::bill_gas, module)?)?;
    module.add_function(wrap_pyfunction!(read, module)?)
}
