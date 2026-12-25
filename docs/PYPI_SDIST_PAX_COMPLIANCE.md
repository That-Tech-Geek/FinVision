# PyPI Source Distribution PAX Compliance

## Root cause
The Python package build requirement allowed Maturin 1.7+. Maturin 1.14.0 changed sdist tar headers from GNU to POSIX PAX. PyPI currently warns about GNU-style headers and has announced that it intends to reject them in a future enforcement phase.

## Changes
- [x] Raise the minimum build backend to Maturin 1.14.0.
- [x] Pin CI to the same supported Maturin range.
- [x] Build the sdist in CI using the PEP 517 build frontend.
- [x] Inspect every extracted tar member header and reject GNU long-name/long-link/sparse records.
- [x] Reject GNU sparse and non-standard vendor PAX attributes.
- [ ] Confirm the CI-built archive passes the compliance check.
- [ ] Make the next release from the updated build pipeline.

## Release procedure
From the `python/` directory:

```bash
python -m pip install --upgrade "maturin>=1.14.0,<2.0" build
python -m build --sdist --outdir dist
python scripts/check_sdist.py dist/finvision-*.tar.gz
```

Only upload the newly generated, verified archive. Existing PyPI files are immutable and do not need to be replaced.
