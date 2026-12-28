export RUSTFLAGS := "-D warnings"

default: ci

# Everything CI gates on, runnable locally.
ci: test speed lint msrv deny package python site-build

test:
    cargo test --locked --all-features
    cargo test --locked

# A million bills in under a second, in an optimised build.
speed:
    cargo test --locked --release --test bills -- --ignored --nocapture

lint:
    cargo fmt --all --check
    cargo clippy --locked --all-targets --all-features
    cargo clippy --locked --all-targets
    RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features

# The suite on the oldest supported Rust, in its own directory: the lock and the cache of `test` stay as they are.
msrv:
    CARGO_TARGET_DIR=target/msrv cargo +1.85.0 test --locked --all-features

# Advisories, licences and sources of both dependency trees.
deny:
    cargo deny --locked check
    cargo deny --locked --manifest-path python/Cargo.toml check

package:
    cargo package --locked --allow-dirty

# The Python package (its own Cargo workspace in python/): built into python/.venv, linted, typed, its stubs, command
# and documentation tested, its wheel and sdist checked.
[working-directory: 'python']
python:
    cargo fmt --check
    cargo clippy --locked --all-targets
    uv venv -q --allow-existing --python 3.11
    uv pip install -q --group dev
    .venv/bin/maturin develop -q --uv
    .venv/bin/ruff format --check . && .venv/bin/ruff check .
    .venv/bin/mypy src tests
    .venv/bin/python -m mypy.stubtest stromkennzeichnung._native
    rm -rf target/dist && .venv/bin/maturin build -q -o target/dist && .venv/bin/maturin sdist -o target/dist
    STROMKENNZEICHNUNG_DIST=target/dist .venv/bin/pytest -q

# The website, served with live reload.
site:
    zola --root site serve

# The website built with its internal links checked, as the Pages workflow builds it.
site-build:
    zola --root site build

# The picture a shared link shows (needs rsvg-convert).
og:
    rsvg-convert site/og.svg -o site/static/og.png
