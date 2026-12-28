# Contributing

1. Open an issue describing the problem or proposed subsystem.
2. Keep changes modular and document public interfaces.
3. Add tests for behavior and error paths.
4. Run the checks relevant to your change:
   - `cargo test --workspace`
   - `cmake -S . -B build && cmake --build build && ctest --test-dir build --output-on-failure`
   - `cd services/go && go test ./...`
   - `python3 tools/python/check_project.py`
5. Do not submit proprietary Apple source, leaked SDKs, copyrighted system assets, or binaries without redistribution rights.

Cross-language boundaries must be explicit and documented. Avoid adding dependencies without checking their license, maintenance status, and target-platform support.
