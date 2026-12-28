#!/usr/bin/env python3
"""Small repository sanity check; does not build platform-specific components."""

from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
REQUIRED = (
    "Cargo.toml",
    "CMakeLists.txt",
    "README.md",
    "crates/neo-core/src/lib.rs",
    "engine/c/src/neo_platform.c",
    "engine/cpp/src/neo_engine.cpp",
)

missing = [item for item in REQUIRED if not (ROOT / item).is_file()]
if missing:
    print("Missing required project files:")
    for item in missing:
        print(f" - {item}")
    sys.exit(1)

print("NeoOS repository structure: OK")
