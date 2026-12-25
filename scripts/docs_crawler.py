#!/usr/bin/env python3
"""Check that source routes/APIs/modules are documented and Markdown links resolve.

No dependencies and no network access. Run:
    python scripts/docs_crawler.py --check
"""

from __future__ import annotations

import argparse
import ast
import re
import sys
from pathlib import Path
from urllib.parse import unquote, urlparse

ROOT = Path(__file__).resolve().parents[1]
ROUTES_FILE = ROOT / "server" / "main.py"
API_DOC = ROOT / "docs" / "API.md"
PYTHON_EXPORTS = ROOT / "python" / "finvision_model" / "__init__.py"
PYTHON_README = ROOT / "python" / "README.md"
RUST_LIB = ROOT / "finmodel" / "src" / "lib.rs"
RUST_README = ROOT / "finmodel" / "README.md"
MARKDOWN_LINK = re.compile(r"!?" + r"\[[^\]]*\]\(([^)]+)\)")


def fail(message: str, errors: list[str]) -> None:
    errors.append(message)


def discover_routes(errors: list[str]) -> list[tuple[str, str, str, str]]:
    tree = ast.parse(ROUTES_FILE.read_text(encoding="utf-8"))
    routes: list[tuple[str, str, str, str]] = []

    for node in ast.walk(tree):
        if not isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
            continue
        for decorator in node.decorator_list:
            if not isinstance(decorator, ast.Call):
                continue
            func = decorator.func
            if not (
                isinstance(func, ast.Attribute)
                and isinstance(func.value, ast.Name)
                and func.value.id == "app"
                and func.attr.lower() in {"get", "post", "put", "patch", "delete"}
            ):
                continue
            if not decorator.args or not isinstance(decorator.args[0], ast.Constant):
                fail(f"Route {node.name} uses a non-literal path.", errors)
                continue
            path = decorator.args[0].value
            if not isinstance(path, str):
                fail(f"Route {node.name} has a non-string path.", errors)
                continue
            description = ast.get_docstring(node)
            if not description:
                fail(f"Route {func.attr.upper()} {path} has no docstring.", errors)
                description = "UNDOCUMENTED"
            routes.append((func.attr.upper(), path, node.name, description.splitlines()[0]))

    return sorted(routes)


def discover_python_exports(errors: list[str]) -> list[str]:
    tree = ast.parse(PYTHON_EXPORTS.read_text(encoding="utf-8"))
    exports: list[str] | None = None
    for node in tree.body:
        if isinstance(node, (ast.Assign, ast.AnnAssign)):
            targets = node.targets if isinstance(node, ast.Assign) else [node.target]
            if any(isinstance(target, ast.Name) and target.id == "__all__" for target in targets):
                value = node.value
                try:
                    exports = ast.literal_eval(value)
                except (ValueError, TypeError):
                    fail("Python __all__ must be a literal list or tuple.", errors)
    if exports is None or not isinstance(exports, (list, tuple)):
        fail("Could not discover Python public exports from __all__.", errors)
        return []
    return [str(item) for item in exports]


def discover_rust_modules(errors: list[str]) -> list[str]:
    source = RUST_LIB.read_text(encoding="utf-8")
    modules = re.findall(r"^\s*pub\s+mod\s+([A-Za-z_][A-Za-z0-9_]*)\s*;", source, re.M)
    if not modules:
        fail("No public Rust modules found in finmodel/src/lib.rs.", errors)
    return sorted(set(modules))


def check_markdown_links(errors: list[str]) -> int:
    files = [ROOT / "README.md", ROOT / "CONTRIBUTING.md"]
    files.extend(sorted((ROOT / "docs").rglob("*.md")))
    files.extend(sorted((ROOT / "python").glob("*.md")))
    files.append(ROOT / "finmodel" / "README.md")

    broken = 0
    for markdown_file in files:
        if not markdown_file.exists():
            continue
        text = markdown_file.read_text(encoding="utf-8")
        for raw_target in MARKDOWN_LINK.findall(text):
            target = raw_target.strip().split(maxsplit=1)[0].strip("<>")
            parsed = urlparse(target)
            if parsed.scheme or parsed.netloc or target.startswith("#"):
                continue
            path_part = unquote(parsed.path)
            if not path_part:
                continue
            candidate = (markdown_file.parent / path_part).resolve()
            if not candidate.exists():
                broken += 1
                fail(
                    f"Broken Markdown link in {markdown_file.relative_to(ROOT)}: {target}",
                    errors,
                )
    return broken


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="check coverage; do not edit files")
    args = parser.parse_args()

    errors: list[str] = []
    routes = discover_routes(errors)
    exports = discover_python_exports(errors)
    rust_modules = discover_rust_modules(errors)

    api_text = API_DOC.read_text(encoding="utf-8") if API_DOC.exists() else ""
    python_text = PYTHON_README.read_text(encoding="utf-8")
    rust_text = RUST_README.read_text(encoding="utf-8")

    for method, path, _handler, _description in routes:
        if f"{method} {path}" not in api_text:
            fail(f"API docs are missing route: {method} {path}", errors)

    for name in exports:
        if not re.search(rf"\b{re.escape(name)}\b", python_text):
            fail(f"Python README does not mention public export: {name}", errors)

    for module in rust_modules:
        if not re.search(rf"\b{re.escape(module)}\b", rust_text):
            fail(f"Rust README does not document public module: {module}", errors)

    broken_links = check_markdown_links(errors)

    print(f"Documentation scan: {len(routes)} API routes, "
          f"{len(exports)} Python exports, {len(rust_modules)} Rust modules, "
          f"{broken_links} broken links.")
    if errors:
        for error in errors:
            print(f"ERROR: {error}", file=sys.stderr)
        return 1

    print("Documentation coverage and local links are complete.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
