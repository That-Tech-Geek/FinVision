#!/usr/bin/env python3
"""Fail if an sdist contains GNU/V7 tar headers or forbidden extensions."""
from __future__ import annotations

import sys
import tarfile
from pathlib import Path

FORBIDDEN_TYPES = {
    tarfile.GNUTYPE_LONGNAME,
    tarfile.GNUTYPE_LONGLINK,
    tarfile.GNUTYPE_SPARSE,
}
FORBIDDEN_PAX_PREFIXES = ("SCHILY.", "LIBARCHIVE.", "GNU.sparse")


def verify(path: Path) -> None:
    with tarfile.open(path, mode="r:gz") as archive:
        members = archive.getmembers()
        if not members:
            raise SystemExit(f"ERROR: {path} is empty")

        for member in members:
            if member.type in FORBIDDEN_TYPES:
                raise SystemExit(
                    f"ERROR: GNU tar extension {member.type!r} in {member.name!r}"
                )
            forbidden = [
                key for key in member.pax_headers
                if key.startswith(FORBIDDEN_PAX_PREFIXES)
            ]
            if forbidden:
                raise SystemExit(
                    f"ERROR: forbidden PAX vendor/sparse attributes in "
                    f"{member.name!r}: {forbidden}"
                )

            # GNU tar identifies itself with b"ustar " while POSIX USTAR/PAX
            # uses b"ustar\0". PAX headers are consumed by tarfile, so inspect
            # the underlying member header at its recorded offset.
            archive.fileobj.seek(member.offset)
            header = archive.fileobj.read(512)
            if len(header) != 512 or header[257:263] != b"ustar\0":
                magic = header[257:263] if len(header) >= 263 else b"<truncated>"
                raise SystemExit(
                    f"ERROR: non-POSIX/GNU-style tar header in "
                    f"{member.name!r}: magic={magic!r}"
                )

    print(f"PASS: {path} contains readable POSIX USTAR/PAX members only")


if __name__ == "__main__":
    if len(sys.argv) < 2:
        raise SystemExit("Usage: check_sdist.py dist/*.tar.gz")
    for filename in sys.argv[1:]:
        verify(Path(filename))
