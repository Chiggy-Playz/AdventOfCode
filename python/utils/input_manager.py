import inspect
from pathlib import Path
from typing import Literal, Optional, overload

from .paths import inputs_path


@overload
def get_input(
    full_path: Optional[str] = None, lines: Literal[True] = True, testing: bool = False
) -> list[str]: ...


@overload
def get_input(
    full_path: str | None = None,
    lines: Literal[False] = False,
    testing: bool = False,
) -> str: ...


def get_input(full_path: str | None = None, lines=True, testing=False):
    # python/<year>/dayNN.py  ->  <repo>/inputs/<year>/dayNN[.test.1].txt
    script = Path(full_path or inspect.stack()[1].filename).resolve()
    name = script.stem + (".test.1" if testing else "") + ".txt"
    with open(inputs_path / script.parent.name / name) as f:
        return [line.strip("\n") for line in f] if lines else f.read()
