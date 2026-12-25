# PyPI Source Distribution PAX Compliance

## Root cause
The Python package build requirement allowed Maturin 1.7+. Maturin 1.14.0 changed sdist tar headers from GNU to POSIX PAX. PyPI currently warns about GNU-style headers and has announced that it intends to reject them in a future enforcement phase.

## Changes
- [x] Raise the minimum build backend to Maturin 1.14.0.
- [x] Pin CI to the same supported Maturin range.
- [x] Build the sdist in CI using the PEP 517 build frontend.
- [x] Inspect every archive member header and reject GNU long-name/long-link/sparse records.
- [x] Reject GNU sparse and non-standard vendor PAX attributes.
- [x] Confirm the CI-built archive passes the compliance check.

## Validation
Verified on GitHub Actions run [51818295048](https://github.com/That-Tech-Geek/FinVision/actions/runs/51818295048):
- Native Rust/Python extension build: passed.
- Python test suite: 3 passed.
- PEP 517 source distribution build: passed.
- PAX archive compliance check: passed for `finvision-0.1.0.tar.gz`.

The next release must be built from this updated pipeline. The existing PyPI release files are not modified.

## Release procedure
From the `python/` directory:

```bash
python -m pip install --upgrade "maturin>=1.14.0,<2.0" build
python -m build --sdist --outdir dist
python scripts/check_sdist.py dist/finvision-*.tar.gz
```

Only upload the newly generated, verified archive. Existing PyPI files are immutable and do not need to be replaced.
