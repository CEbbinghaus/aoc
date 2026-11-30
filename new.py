#!/usr/bin/env python3
"""Scaffold a new Advent of Code solution from a reference template."""

import argparse
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
REFERENCES = ROOT / "references"


def git_files(directory: Path) -> list[str]:
    """Files under `directory` (tracked or untracked) that .gitignore doesn't exclude."""
    result = subprocess.run(
        ["git", "ls-files", "--cached", "--others", "--exclude-standard", "-z"],
        cwd=directory, capture_output=True, text=True, check=True,
    )
    return [f for f in result.stdout.split("\0") if f]


def main() -> None:
    parser = argparse.ArgumentParser(description="Create a new AoC solution.")
    parser.add_argument("year", type=int)
    parser.add_argument("day", type=int)
    parser.add_argument("-l", "--language", default="rust")
    args = parser.parse_args()

    template = REFERENCES / args.language
    target = ROOT / str(args.year) / f"day{args.day}"

    if not template.is_dir():
        available = ", ".join(sorted(p.name for p in REFERENCES.iterdir() if p.is_dir()))
        sys.exit(f"No reference for '{args.language}'. Available: {available}")
    if target.exists():
        sys.exit(f"Solution already exists: {target.relative_to(ROOT)}")

    for file in git_files(template):
        (target / file).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(template / file, target / file)
    print(f"Created {target.relative_to(ROOT)} from references/{args.language}")


if __name__ == "__main__":
    main()
