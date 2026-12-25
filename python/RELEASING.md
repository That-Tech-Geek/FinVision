# Releasing FinVision (PyPI: `finvision`)

The Python package release is built from the repository root using the Rust engine and PyO3 extension.

## Package identity

The PyPI distribution name in `python/pyproject.toml` and the pending Trusted Publisher project name must both be exactly `finvision`. The import namespace remains `finvision_model`.

## Version synchronization

Before a release, keep the distribution name set to `finvision` and keep these three version values identical:

- `python/pyproject.toml` → `[project].version`
- `finmodel-python/Cargo.toml` → `[package].version`
- `python/finvision_model/__init__.py` → `__version__`

The release workflow fails before building if they differ.

## Release procedure

1. Update the version in all three locations and update `python/CHANGELOG.md`.
2. Merge the release candidate into `main` only after Rust and Python CI pass.
3. Publish from a version tag such as `v0.2.0`, or use an explicitly named `release:` commit on `main`.
4. The release workflow runs the Python tests, builds Linux/macOS/Windows wheels and an sdist, validates the bundle with Twine, then publishes through PyPI Trusted Publishing in the `pypi` GitHub environment.

Ordinary documentation and maintenance commits on `main` do not publish to PyPI.

Install the published package with `python -m pip install "finvision[all]"`; import it with `import finvision_model`.

## Local build

From the repository root:

```bash
python -m pip install maturin
cd python
maturin develop --release --extras all
python -m pytest -q
```
