//! README and website state what the library computes, and the same in both languages.

use std::collections::BTreeSet;

use rust_decimal::{Decimal, RoundingStrategy};
use rust_decimal_macros::dec;
use stromkennzeichnung::Source::{self, *};
use stromkennzeichnung::{Delivery, Label, LabelMix, Mix, Origin, Portfolio, Reference, Share};

const README: &str = include_str!("../README.md");
const LANDING: &str = include_str!("../site/content/_index.md");

/// The example of README.md; its code runs as a doctest.
fn example() -> Label {
    let german = [
        (Coal, dec!(22.3)),
        (NaturalGas, dec!(14.7)),
        (OtherFossil, dec!(1.4)),
        (Renewable, dec!(10.7)),
        (Eeg, dec!(50.9)),
    ];
    let unknown = [
        (Nuclear, dec!(3.7)),
        (Coal, dec!(64.4)),
        (NaturalGas, dec!(27.4)),
        (OtherFossil, dec!(2.7)),
        (Renewable, dec!(1.8)),
    ];
    let (german, unknown) = (Mix::new(german, dec!(300)).unwrap(), Mix::new(unknown, dec!(775)).unwrap());
    let reference = Reference::new(2025, "BDEW, 13.04.2026", german, unknown).unwrap();
    Portfolio::new(2025)
        .rest(Delivery::new(60_000_000).remainder(Origin::Unknown))
        .product("Ökostrom", Delivery::new(39_999_100).guarantees("NO", 40_000))
        .label(&reference)
        .unwrap()
}

#[test]
fn the_readme_shows_what_its_example_prints() {
    assert!(README.contains(&format!("```text\n{}```", example())));
    let short = Delivery::new(85_100).guarantees("NO", 85);
    let reference = Reference::new(
        2025,
        "test",
        Mix::new([(Coal, dec!(50)), (Eeg, dec!(50))], dec!(0)).unwrap(),
        Mix::of(Coal, dec!(0)).unwrap(),
    );
    let refusal =
        Portfolio::new(2025).product("Ökostrom", short).label(&reference.unwrap()).unwrap_err().to_string();
    assert!(README.replace("\n  ", " ").contains(&refusal), "{refusal}");
}

#[test]
fn the_landing_page_shows_the_example() {
    let label = example();
    let mixes = [label.total(), &label.products()[0], label.remaining().unwrap(), label.german()];
    for mix in &mixes {
        assert!(LANDING.contains(&format!("co2 = \"{}\", waste = \"{}\"", mix.co2(), mix.waste())));
    }
    for source in Source::ALL.into_iter().filter(|&source| source != TenantEeg) {
        let shares =
            mixes.iter().map(|mix| mix.share(source).map(|s| s.percent.to_string()).unwrap_or_default());
        let line = format!("shares = [\"{}\"]", shares.collect::<Vec<_>>().join("\", \""));
        assert!(
            LANDING.lines().any(|l| l.contains(&format!("\"{}\"", source.key())) && l.contains(&line)),
            "{line}"
        );
    }
}

#[test]
fn the_worked_example_is_what_the_library_computes() {
    let page = include_str!("../site/content/docs/rules.md");
    let page = page.split("{#example}").nth(1).unwrap().split("{#bills}").next().unwrap();
    let label = example();
    let (total, remaining) = (label.total(), label.remaining().unwrap());
    let row = |name: &str, exact: String, shown: String| {
        let row = page.lines().find(|line| line.starts_with(&format!("| {name} |"))).expect(name);
        assert!(row.ends_with(&format!("| {exact} | {shown} |")), "{row}: {exact}, {shown}");
    };
    let share = |name: &str, mix: &LabelMix, source| {
        let share = mix.share(source).unwrap();
        row(name, format!("{} %", share.exact.round_dp(4).normalize()), format!("{} %", share.percent));
    };
    share("Coal, remaining mix", remaining, Coal);
    share("Renewable with guarantees, green product", label.product("Ökostrom").unwrap(), Renewable);
    share("Coal, total mix", total, Coal);
    let (all, unknown) = (label.register().delivered_kwh, label.unknown().unwrap());
    let grams = unknown.co2() * Decimal::from(unknown.kwh().unwrap()) / Decimal::from(all);
    row("CO₂, total mix", format!("{} g", grams.round_dp(4)), format!("{} g", total.co2()));
    row("CO₂, remaining mix", format!("{} g", dec!(775) * dec!(0.491)), format!("{} g", remaining.co2()));

    // Why the shown share is not the commercially rounded one.
    let shares: Vec<_> = total.shares().iter().collect();
    let commercially =
        |share: &&Share| share.exact.round_dp_with_strategy(1, RoundingStrategy::MidpointAwayFromZero);
    let rounded: Vec<_> = shares.iter().map(|share| commercially(share).to_string()).collect();
    let sum: Decimal = shares.iter().map(commercially).sum();
    assert!(page.contains(&format!("{} = {sum} %", rounded.join(" + "))));
    let down: Decimal = shares.iter().map(|share| share.exact.trunc_with_scale(1)).sum();
    assert!(page.contains(&format!("to {down} % together")));
    let raised = shares.iter().filter(|share| share.percent > share.exact);
    assert_eq!(raised.map(|share| share.source).collect::<Vec<_>>(), [Coal, Renewable]);
    for source in [Coal, NaturalGas, Renewable] {
        assert!(page.contains(&format!("{} %", total.share(source).unwrap().exact.round_dp(4))));
    }
}

#[test]
fn pages_load_nothing_from_other_hosts() {
    let templates = concat!(env!("CARGO_MANIFEST_DIR"), "/site/templates");
    let files = std::fs::read_dir(templates).unwrap().map(|file| file.unwrap().path());
    let mut pages: Vec<_> = files.map(|path| std::fs::read_to_string(path).unwrap()).collect();
    pages.push(include_str!("../site/static/css/main.css").to_owned());
    for page in pages {
        for foreign in ["src=\"http", "src=\"//", "url(http", "url(//", "@import", "stylesheet\" href=\"http"]
        {
            assert!(!page.contains(foreign), "{foreign}");
        }
    }
}

#[test]
fn titles_and_descriptions_fit_a_search_result() {
    let docs = concat!(env!("CARGO_MANIFEST_DIR"), "/site/content/docs");
    let pages =
        std::fs::read_dir(docs).unwrap().map(|file| std::fs::read_to_string(file.unwrap().path()).unwrap());
    let texts = pages.chain([include_str!("../site/config.toml").to_owned()]);
    for text in texts {
        for line in text.lines() {
            for (key, most) in [("search_title = ", 65), ("title_long = ", 65), ("description = ", 165)] {
                if let Some(value) = line.strip_prefix(key) {
                    assert!(value.chars().count() - 2 <= most, "{value}");
                }
            }
        }
    }
}

/// The numbers in the text of a page, without code and links.
fn numbers(page: &str, german: bool) -> BTreeSet<String> {
    // The figures of the landing page stand only on the English one.
    let page = match page.split_once("[extra.label]") {
        Some((before, after)) => format!("{before}{}", after.split_once("[[extra.cards]]").unwrap().1),
        None => page.to_owned(),
    };
    let page = page.replace("Apache-2.0", "").replace("CPython 3.11", "").replace(" 3.14,", "");
    let prose: String = page.split("```").step_by(2).collect();
    let prose: String = prose.split('`').step_by(2).collect();
    let prose = prose.split("](").enumerate().map(|(i, part)| match part.split_once(')') {
        Some((_, rest)) if i > 0 => rest,
        _ => part,
    });
    let (thousands, point) = if german { ('.', ',') } else { (',', '.') };
    prose
        .flat_map(|part| part.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == ',')))
        .map(|number| number.trim_matches([',', '.']))
        // Dates are written the German way on both.
        .map(|number| match number.split('.').map(str::len).collect::<Vec<_>>()[..] {
            [2, 2, 4] => number.to_owned(),
            _ => number.replace(thousands, "").replace(point, "."),
        })
        .filter(|number| !number.is_empty())
        .collect()
}

#[test]
fn both_languages_state_the_same_numbers_and_code() {
    macro_rules! pages {
        ($($name:literal),+) => {[$((
            $name,
            include_str!(concat!("../site/content/", $name, ".md")),
            include_str!(concat!("../site/content/", $name, ".de.md")),
        )),+]};
    }
    let pages = pages![
        "_index",
        "docs/_index",
        "docs/getting-started",
        "docs/label",
        "docs/data",
        "docs/rules",
        "docs/gas",
        "docs/python",
        "docs/glossary"
    ];
    let ids = |page: &str| {
        page.split("{#").skip(1).map(|p| p.split('}').next().unwrap().to_owned()).collect::<Vec<_>>()
    };
    let code = |page: &str| -> Vec<String> {
        let blocks = page.split("```").skip(1).step_by(2);
        let lines = blocks
            .flat_map(|block| block.lines().map(|line| line.split(['#', '/']).next().unwrap().trim_end()));
        lines.filter(|line| !line.is_empty()).map(str::to_owned).collect()
    };
    for (name, english, german) in pages {
        assert_eq!(numbers(english, false), numbers(german, true), "{name}");
        assert_eq!(ids(english), ids(german), "{name}");
        assert_eq!(code(english), code(german), "{name}");
        let terms = |page: &str| -> Vec<String> {
            page.lines()
                .filter(|l| l.starts_with("term = ") || l.starts_with("en = "))
                .map(str::to_owned)
                .collect()
        };
        assert_eq!(terms(english), terms(german), "{name}");
    }
}

/// The macro `dec!` expands to `rust_decimal::…`, which a doctest finds and a new project only if it is added.
#[test]
fn the_install_lines_name_every_crate_the_examples_need() {
    let pages = [
        README,
        include_str!("../site/content/docs/getting-started.md"),
        include_str!("../site/content/docs/getting-started.de.md"),
    ];
    for page in pages {
        let install = "cargo add stromkennzeichnung\ncargo add rust_decimal rust_decimal_macros ";
        assert!(page.contains(install) && page.contains("use rust_decimal_macros::dec;"));
    }
}

#[test]
fn every_page_is_in_both_languages() {
    let docs = concat!(env!("CARGO_MANIFEST_DIR"), "/site/content/docs");
    let names: BTreeSet<_> = std::fs::read_dir(docs)
        .unwrap()
        .map(|file| file.unwrap().file_name().into_string().unwrap())
        .collect();
    for name in names.iter().filter(|name| !name.ends_with(".de.md")) {
        assert!(names.contains(&name.replace(".md", ".de.md")), "{name}");
    }
    assert_eq!(names.len(), 2 * 8, "add a new page to the tests above");
}

#[test]
fn the_gas_page_shows_what_its_example_prints() {
    use stromkennzeichnung::gas::{self, Mix, Source};
    let of = |source, co2| Mix::of(source, co2).unwrap();
    let (biomethane, natural_gas) = (of(Source::RenewableGas, dec!(0)), of(Source::OtherGas, dec!(181.4)));
    let tariff = Mix::blend([(dec!(10), biomethane), (dec!(90), natural_gas)]).unwrap();
    let bill = gas::bill([(3_000, natural_gas), (9_000, tariff)]).unwrap();
    let pages = [include_str!("../site/content/docs/gas.md"), include_str!("../site/content/docs/gas.de.md")];
    for page in pages {
        assert!(page.contains(&format!("```text\n{bill}```")));
    }
    // EBeV 2030: t CO₂ per GJ × GJ per MWh of gross calorific value; 3.6 GJ per MWh of net calorific value.
    assert_eq!((dec!(0.0558) * dec!(3.2508) * dec!(1000)).round_dp(1), natural_gas.co2());
    assert_eq!((dec!(0.0558) * dec!(3.6) * dec!(1000)).round_dp(0), dec!(201));
}

#[test]
fn the_website_and_the_changelog_name_the_version() {
    let version = env!("CARGO_PKG_VERSION");
    assert!(include_str!("../site/config.toml").contains(&format!("\nversion = \"{version}\"\n")));
    assert!(include_str!("../CHANGELOG.md").contains(&format!("\n## {version} (")));
}

#[cfg(feature = "serde")]
#[test]
fn the_case_on_the_data_page_is_valid() {
    let page = include_str!("../site/content/docs/data.md");
    let json = page.split("```json\n").nth(1).unwrap().split("```").next().unwrap();
    let case: stromkennzeichnung::Case = serde_json::from_str(json).unwrap();
    let example: stromkennzeichnung::Case =
        serde_json::from_str(include_str!("../examples/case.json")).unwrap();
    assert_eq!(case.portfolio, example.portfolio);
    assert_eq!(case.label().unwrap().products().len(), 1);
}
