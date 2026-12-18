#!/usr/bin/env python3
"""Pack a manifest and Wasm module into one .csd-plugin file. Python stdlib only."""

import base64
import json
import sys
from pathlib import Path


MAX_MANIFEST_BYTES = 128 * 1024
MAX_WASM_BYTES = 1024 * 1024


def main(argv: list[str]) -> int:
    if len(argv) != 4:
        print(f"usage: {argv[0]} <manifest.json> <module.wasm> <output.csd-plugin>", file=sys.stderr)
        return 2
    manifest_path, wasm_path, output_path = map(Path, argv[1:])
    try:
        # Stat-cap before reading: the host rejects oversized packages, and
        # loading a multi-GB input first would OOM this script instead.
        if manifest_path.stat().st_size > MAX_MANIFEST_BYTES:
            print(f"{argv[0]}: manifest exceeds {MAX_MANIFEST_BYTES} bytes", file=sys.stderr)
            return 1
        if wasm_path.stat().st_size > MAX_WASM_BYTES:
            print(f"{argv[0]}: wasm module exceeds {MAX_WASM_BYTES} bytes", file=sys.stderr)
            return 1
        resolved = {manifest_path.resolve(), wasm_path.resolve()}
        if output_path.resolve() in resolved:
            print(f"{argv[0]}: output must not overwrite an input", file=sys.stderr)
            return 1
        manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
        wasm = wasm_path.read_bytes()
    except (OSError, UnicodeDecodeError, json.JSONDecodeError) as exc:
        print(f"{argv[0]}: {exc}", file=sys.stderr)
        return 1

    package = {"manifest": manifest, "wasm_base64": base64.b64encode(wasm).decode("ascii")}
    data = json.dumps(package, sort_keys=True, separators=(",", ":"), ensure_ascii=False) + "\n"
    try:
        # "xb": refuse an existing output (or a symlink to one) instead of
        # silently clobbering the previous package or its target.
        with output_path.open("xb") as handle:
            handle.write(data.encode("utf-8"))
    except OSError as exc:
        print(f"{argv[0]}: {exc}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
