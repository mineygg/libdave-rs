"""The type stubs must describe the compiled module exactly, parameter names included."""

import ast
import inspect
import pathlib
import sys

import pytest

import libdave_rs._native as native

# abi3 extension modules only expose `__text_signature__` from Python 3.10. Keyword arguments
# work everywhere (test_basic.py uses them); this file just cannot introspect them on 3.9.
pytestmark = pytest.mark.skipif(
    sys.version_info < (3, 10), reason="abi3 text signatures need Python 3.10+"
)

STUB = pathlib.Path(native.__file__).with_name("_native.pyi")
TREE = ast.parse(STUB.read_text())


def _params(fn: ast.FunctionDef) -> list:
    return [a.arg for a in fn.args.args if a.arg != "self"]


def _runtime_params(obj) -> list:
    text = getattr(obj, "__text_signature__", None)
    assert text, f"{obj!r} has no signature"
    sig = inspect.signature(obj)
    return [p for p in sig.parameters if p != "self"]


def _members():
    for node in TREE.body:
        if isinstance(node, ast.ClassDef):
            for item in node.body:
                if isinstance(item, ast.FunctionDef) and item.name not in (
                    "__enter__",
                    "__exit__",
                    "__init__",
                ):
                    is_prop = any(ast.unparse(d) == "property" for d in item.decorator_list)
                    yield pytest.param(node.name, item, is_prop, id=f"{node.name}.{item.name}")


@pytest.mark.parametrize("cls, fn, is_prop", list(_members()))
def test_member_matches_stub(cls, fn, is_prop):
    member = inspect.getattr_static(getattr(native, cls), fn.name)
    if is_prop:
        assert isinstance(member, property) or inspect.isgetsetdescriptor(member), (
            f"{cls}.{fn.name} should be a property"
        )
        return
    assert _runtime_params(getattr(getattr(native, cls), fn.name)) == _params(fn)


@pytest.mark.parametrize(
    "cls",
    [n for n in TREE.body if isinstance(n, ast.ClassDef) and any(
        isinstance(i, ast.FunctionDef) and i.name == "__init__" for i in n.body)],
    ids=lambda n: n.name,
)
def test_constructor_matches_stub(cls):
    init = next(i for i in cls.body if isinstance(i, ast.FunctionDef) and i.name == "__init__")
    assert _runtime_params(getattr(native, cls.name)) == _params(init)


@pytest.mark.parametrize(
    "fn", [n for n in TREE.body if isinstance(n, ast.FunctionDef)], ids=lambda n: n.name
)
def test_function_matches_stub(fn):
    assert _runtime_params(getattr(native, fn.name)) == _params(fn)


def test_result_fields_exist():
    for node in TREE.body:
        if isinstance(node, ast.ClassDef):
            fields = [i.target.id for i in node.body if isinstance(i, ast.AnnAssign)]
            for field in fields:
                assert hasattr(getattr(native, node.name), field), f"{node.name}.{field}"
