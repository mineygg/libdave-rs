#!/usr/bin/env python3
"""Fails if the Python bindings drift from the Node bindings.

Everything Node exports (classes, methods, getters, parameter names, result fields, enum
values, async-ness) must exist in Python under the same snake_case name, as far as the
language allows. Python may add things on top; those are listed in PYTHON_ONLY so that a
new difference is always a conscious decision.

    python scripts/check-parity.py

Reads the Rust sources of libdave-node and the type stubs of libdave-py, so nothing needs to
be compiled.
"""

from __future__ import annotations

import ast
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
NODE_SRC = ROOT / "crates/libdave-node/src"
PY_PKG = ROOT / "crates/libdave-py/python/libdave_rs"

# Node exports that Python names differently or provides in another form.
#   enums:   Python uses IntEnum members in UPPER_CASE (see _enums.py).
#   classes: a Python alias with the Node name must exist next to the Python name.
CLASS_ALIASES = {"DaveSessionManager": "SessionManager"}

# Things only Python has. Methods every class gets from Python's own protocols are implicit.
IMPLICIT = {"__enter__", "__exit__"}
PYTHON_ONLY = {
    # Extra convenience on top of the Node API.
    ("SessionManager", "get_last_epoch_authenticator"),
    ("SessionManager", "get_pairwise_fingerprint"),
    ("SessionManager", "get_pairwise_fingerprint_sync"),
    # Blocking twin of the awaitable `get_pairwise_fingerprint` (Node only has the Promise).
    ("Session", "get_pairwise_fingerprint_sync"),
}
PYTHON_ONLY_CLASSES = {"DaveError", "DestroyedError"}  # Node throws plain `Error`s


# ---------------------------------------------------------------- Node (Rust) side


def strip_comments(src: str) -> str:
    return re.sub(r"//[^\n]*", "", src)


def split_args(text: str) -> list[str]:
    parts, depth, cur = [], 0, ""
    for ch in text:
        if ch in "(<[":
            depth += 1
        elif ch in ")>]":
            depth -= 1
        if ch == "," and depth == 0:
            parts.append(cur)
            cur = ""
        else:
            cur += ch
    if cur.strip():
        parts.append(cur)
    return parts


def fn_args(src: str, open_paren: int) -> list[str]:
    depth, i = 0, open_paren
    while True:
        if src[i] == "(":
            depth += 1
        elif src[i] == ")":
            depth -= 1
            if depth == 0:
                break
        i += 1
    names = []
    for part in split_args(src[open_paren + 1 : i]):
        name = part.split(":")[0].strip()
        if name and not re.fullmatch(r"&?\s*(mut\s+)?self", name):
            names.append(name)
    return names


FN = re.compile(r"#\[(?:napi_derive::)?napi(?:\((?P<attr>[^\]]*)\))?\]\s*pub fn (?P<name>\w+)\s*(?P<paren>\()", re.S)


def parse_node() -> dict:
    classes, objects, enums, functions = {}, {}, {}, {}
    for path in sorted(NODE_SRC.glob("*.rs")):
        src = strip_comments(path.read_text())

        for m in re.finditer(r"#\[napi\]\s*pub enum (\w+)\s*\{(.*?)\n\}", src, re.S):
            enums[m[1]] = {
                v.upper(): int(n) for v, n in re.findall(r"(\w+)\s*=\s*(\d+)", m[2])
            }
        for m in re.finditer(r"#\[napi\(object\)\]\s*pub struct (\w+)\s*\{(.*?)\n\}", src, re.S):
            objects[m[1]] = re.findall(r"pub (\w+)\s*:", m[2])
        for m in re.finditer(r"#\[napi\]\s*pub struct (\w+)", src):
            classes.setdefault(m[1], {})

        impl_spans = []
        for m in re.finditer(r"#\[napi\]\s*impl (\w+)\s*\{", src):
            end = src.index("\n}\n", m.end())
            impl_spans.append((m.start(), end))
            body_start = m.end()
            for f in FN.finditer(src, body_start, end):
                attr = f["attr"] or ""
                kind = (
                    "constructor"
                    if "constructor" in attr
                    else "getter"
                    if "getter" in attr
                    else "method"
                )
                classes[m[1]][f["name"]] = {
                    "kind": kind,
                    "args": fn_args(src, f.start("paren")),
                    "promise": "Promise<" in attr,
                }
        for f in FN.finditer(src):
            if not any(a <= f.start() < b for a, b in impl_spans):
                functions[f["name"]] = {
                    "args": fn_args(src, f.start("paren")),
                    "promise": "Promise<" in (f["attr"] or ""),
                }
    return {"classes": classes, "objects": objects, "enums": enums, "functions": functions}


# ---------------------------------------------------------------- Python side


def ann(node) -> str:
    return ast.unparse(node) if node is not None else ""


def parse_python() -> dict:
    stub = ast.parse((PY_PKG / "_native.pyi").read_text())
    classes, functions, aliases = {}, {}, {}
    for node in stub.body:
        if isinstance(node, ast.ClassDef):
            members, fields = {}, []
            for item in node.body:
                if isinstance(item, ast.FunctionDef):
                    is_prop = any(ann(d) == "property" for d in item.decorator_list)
                    members[item.name] = {
                        "kind": "getter"
                        if is_prop
                        else "constructor"
                        if item.name == "__init__"
                        else "method",
                        "args": [a.arg for a in item.args.args if a.arg != "self"],
                        "returns": ann(item.returns),
                    }
                elif isinstance(item, ast.AnnAssign):
                    fields.append(item.target.id)
            classes[node.name] = {"members": members, "fields": fields}
        elif isinstance(node, ast.FunctionDef):
            functions[node.name] = {
                "args": [a.arg for a in node.args.args],
                "returns": ann(node.returns),
            }
        elif isinstance(node, ast.Assign) and isinstance(node.value, ast.Name):
            aliases[node.targets[0].id] = node.value.id

    # Classes written in Python.
    init = ast.parse((PY_PKG / "__init__.py").read_text())
    exported = set()
    for node in init.body:
        if isinstance(node, ast.ClassDef):
            classes[node.name] = {
                "members": {},
                "fields": [i.target.id for i in node.body if isinstance(i, ast.AnnAssign)],
            }
        elif isinstance(node, ast.Assign) and isinstance(node.value, ast.Name):
            aliases[node.targets[0].id] = node.value.id
        elif isinstance(node, ast.Assign) and getattr(node.targets[0], "id", "") == "__all__":
            exported = {e.value for e in node.value.elts}

    enums = {}
    for node in ast.parse((PY_PKG / "_enums.py").read_text()).body:
        if isinstance(node, ast.ClassDef):
            enums[node.name] = {
                i.targets[0].id: i.value.value for i in node.body if isinstance(i, ast.Assign)
            }
    return {
        "classes": classes,
        "functions": functions,
        "aliases": aliases,
        "enums": enums,
        "exported": exported,
    }


# ---------------------------------------------------------------- comparison


def main() -> int:
    node, py = parse_node(), parse_python()
    problems: list[str] = []
    bad = problems.append

    def resolve(name: str) -> str:
        return py["aliases"].get(name, name)

    # Enums: same members, same values.
    for name, members in node["enums"].items():
        if py["enums"].get(name) != members:
            bad(f"enum {name}: node={members} python={py['enums'].get(name)}")

    # Result objects: same fields.
    for name, fields in node["objects"].items():
        got = py["classes"].get(name, {}).get("fields")
        if got is None:
            bad(f"missing result type {name}")
        elif got != fields:
            bad(f"{name} fields differ: node={fields} python={got}")

    # Free functions.
    for name, spec in node["functions"].items():
        got = py["functions"].get(name)
        if got is None:
            bad(f"missing function {name}()")
        elif got["args"] != spec["args"]:
            bad(f"{name}() args differ: node={spec['args']} python={got['args']}")

    # Classes.
    for name, methods in node["classes"].items():
        if CLASS_ALIASES.get(name) is not None and py["aliases"].get(name) != CLASS_ALIASES[name]:
            bad(f"missing alias {name} = {CLASS_ALIASES[name]}")
        cls = py["classes"].get(resolve(name))
        if cls is None:
            bad(f"missing class {name}")
            continue
        members = cls["members"]
        for mname, spec in methods.items():
            key = "__init__" if spec["kind"] == "constructor" else mname
            got = members.get(key)
            if got is None:
                bad(f"{name}.{mname}: missing in python")
                continue
            if got["kind"] != spec["kind"]:
                bad(f"{name}.{mname}: node {spec['kind']} vs python {got['kind']}")
            if got["args"] != spec["args"]:
                bad(f"{name}.{mname}: args node={spec['args']} python={got['args']}")
            if spec["promise"] and "Awaitable" not in got["returns"]:
                bad(f"{name}.{mname}: node returns a Promise; python must return Awaitable")
        node_names = {("__init__" if s["kind"] == "constructor" else n) for n, s in methods.items()}
        for extra in sorted(set(members) - node_names - IMPLICIT):
            if (resolve(name), extra) not in PYTHON_ONLY:
                bad(f"{name}.{extra}: only in python; add it to Node or to PYTHON_ONLY")

    # Everything Node exports must be importable from the package root.
    node_exports = (
        set(node["classes"]) | set(node["objects"]) | set(node["enums"]) | set(node["functions"])
    )
    for name in sorted(node_exports - py["exported"]):
        bad(f"{name} is not in libdave_rs.__all__")

    # Python-only classes must be intentional.
    known = (
        {resolve(n) for n in node["classes"]} | set(node["objects"]) | set(node["enums"])
    )
    for name in py["classes"]:
        if name not in known and name not in PYTHON_ONLY_CLASSES:
            bad(f"class {name} exists only in python; add it to PYTHON_ONLY_CLASSES if intended")

    if problems:
        print("Python bindings are out of step with the Node bindings:\n", file=sys.stderr)
        print("\n".join(f"  - {p}" for p in problems), file=sys.stderr)
        return 1
    print(
        f"parity ok: {len(node['classes'])} classes, {len(node['objects'])} result types, "
        f"{len(node['enums'])} enums, {len(node['functions'])} functions"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
