#!/usr/bin/env python3
"""Sync Arch Linux Steam runtime dependencies into the raptor-cage PKGBUILD."""

import os
import re
import shlex
import sys
import tempfile
from pathlib import Path
from urllib.request import urlopen


STEAM_PKGBUILD = "https://gitlab.archlinux.org/archlinux/packaging/packages/steam/-/raw/main/PKGBUILD"
LOCAL_PKGBUILD = Path(__file__).resolve().parents[1] / "packaging" / "PKGBUILD"
BLACKLIST = {"curl", "steam-devices", "zenity"}
LOCAL_DEPENDENCIES = ("bubblewrap",)

ASSIGNMENT = re.compile(r"^[ \t]*(depends(?:_x86_64)?)(\+?=)(.*)$", re.MULTILINE)
DEPENDENCY = re.compile(r"([a-zA-Z0-9@._+-]+)(?:(?:[<>]=?|=)[a-zA-Z0-9@._+:~-]+)?")


def parse_array(source):
  """Read literal shell words through the closing parenthesis."""
  lexer = shlex.shlex(source, posix=True, punctuation_chars="()")
  lexer.whitespace_split = True
  if lexer.get_token() != "(":
    raise ValueError("expected a dependency array")
  packages = []
  for token in lexer:
    if token == ")":
      return packages
    dependency = DEPENDENCY.fullmatch(token)
    if not dependency:
      raise ValueError(f"unsupported dependency {token!r}")
    packages.append(token)
  raise ValueError("unterminated dependency array")


def steam_dependencies(source):
  """Collect runtime arrays from the Steam package function only."""
  function = re.search(
    r"^package_steam\s*\(\s*\)\s*\{(.*?)^\}[ \t]*(?:#.*)?$",
    source, re.MULTILINE | re.DOTALL,
  )
  if not function:
    raise ValueError("missing package_steam()")
  body = function.group(1)
  arrays = {}
  for match in ASSIGNMENT.finditer(body):
    name, operator, _ = match.groups()
    if operator == "=":
      arrays[name] = []
    elif name not in arrays:
      raise ValueError(f"missing initial {name} assignment")
    arrays[name].extend(parse_array(body[match.start(3):]))
  for name in ("depends", "depends_x86_64"):
    if not arrays.get(name):
      raise ValueError(f"missing or empty {name} in package_steam()")
  return arrays


def format_array(name, packages):
  """Keep local requirements first and filter upstream entries by package name."""
  entries = list(LOCAL_DEPENDENCIES) if name == "depends" else []
  for package in packages:
    base = DEPENDENCY.fullmatch(package).group(1)
    if base not in BLACKLIST and package not in entries:
      entries.append(package)
  lines = [f"{name}=(", *(f"  {shlex.quote(entry)}" for entry in entries), ")"]
  return "\n".join(lines)


def update_template(template, arrays):
  """Replace the original dependency line or the two generated arrays."""
  block = re.compile(
    r"^depends=\([^\n]*\)$|"
    r"^depends=\(\n(?:  [^\n]+\n)*\)\n"
    r"depends_x86_64=\(\n(?:  [^\n]+\n)*\)$",
    re.MULTILINE,
  )
  matches = list(block.finditer(template))
  if len(matches) != 1 or any(
    not matches[0].start() <= match.start() < matches[0].end()
    for match in ASSIGNMENT.finditer(template)
  ):
    raise ValueError("expected one dependency block in packaging/PKGBUILD")
  replacement = "\n".join(format_array(name, arrays[name]) for name in ("depends", "depends_x86_64"))
  return block.sub(lambda _: replacement, template)


def sync():
  """Download and validate the upstream file before replacing the local template."""
  with urlopen(STEAM_PKGBUILD, timeout=30) as response:
    arrays = steam_dependencies(response.read().decode("utf-8"))
  original = LOCAL_PKGBUILD.read_bytes()
  updated = update_template(original.decode("utf-8"), arrays).encode("utf-8")
  if updated == original:
    print("Dependencies are up to date.")
    return
  with tempfile.TemporaryDirectory(dir=LOCAL_PKGBUILD.parent) as directory:
    output = Path(directory) / "PKGBUILD"
    output.write_bytes(updated)
    output.chmod(LOCAL_PKGBUILD.stat().st_mode)
    os.replace(output, LOCAL_PKGBUILD)
  print("Updated packaging/PKGBUILD.")


if __name__ == "__main__":
  try:
    sync()
  except (OSError, ValueError) as error:
    sys.exit(f"failed to sync Steam dependencies: {error}")
