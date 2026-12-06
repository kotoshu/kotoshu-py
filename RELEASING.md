# Releasing the PyPI `kotoshu` package

**State: 0.1.0 (the HTTP-only client) was published from this repository;
0.1.1 is the first release of the merged package — the Rust engine (abi3
wheel) plus this repository's Python API. Owner decision (2026-12-05): one
package on PyPI.** The retired `kotoshu-native` name is not re-released;
`import kotoshu_native` keeps working as a compatibility name inside
`kotoshu`.

The version is the owner's decision for every release (patch policy) and
must be set in BOTH `pyproject.toml` and `Cargo.toml` (kept in sync —
maturin reads the pyproject) before tagging.

## What the package is

A mixed Rust/Python maturin project:

- `kotoshu.kotoshu_native` — the extension module over the engine crate
  released on crates.io (`kotoshu = "=0.4.1"` in `Cargo.toml`, pinned per
  release; bump the pin when the owner lifts it). The binding surface is
  the same as the kotoshu-rs workspace's `kotoshu-python` member, which
  compiles the identical shim against the engine at HEAD for conformance
  CI.
- `kotoshu` (the Python API under `python/`) — the HTTP client and the
  native backend behind the `KOTOSHU_BACKEND` guard; `requests` is the
  `http` extra.
- `kotoshu_native` (top-level shim under `python/`) — keeps the old import
  name working.

Wheels are **abi3** (`pyo3/abi3-py310`): one wheel per platform serves
every CPython from 3.10; a new CPython minor version needs no rebuild.

## The wheel matrix (`.github/workflows/release.yml`)

| Platform | Runner | Build |
|---|---|---|
| linux x86_64 (manylinux_2_28) | `ubuntu-latest` | container, one cp310-abi3 wheel |
| linux aarch64 (manylinux_2_28) | `ubuntu-24.04-arm` | container, one cp310-abi3 wheel |
| linux emulated: armv7l, ppc64le, s390x, riscv64 | `ubuntu-latest` under QEMU | cibuildwheel, one cp310-abi3 wheel each |
| macOS x86_64 | `macos-15-intel` | host, one wheel |
| macOS arm64 | `macos-15` | host, one wheel |
| windows x64 | `windows-latest` | host, one wheel |

Not shipped: windows-on-arm (no MSVC x64 cross toolchain on arm64 runners),
i686 (the runner container cannot resolve DNS — investigated across eight
runs; see the allow-fail probe step in the workflow), and 32-bit anything.
Every wheel is smoke-tested before upload under CPython 3.10 and 3.13 (the
abi3 claim, checked) with `python_wheel_smoke.py`; `ci.yml` runs the
package tests and the conformance smoke.

## Build and verify locally (publish-free)

```sh
python3 -m venv .venv && . .venv/bin/activate
pip install maturin pytest requests
maturin develop                         # dev loop
maturin build --release --out dist      # one abi3 wheel into dist/
python -m pip install dist/*.whl && python scripts/python_wheel_smoke.py
python -m pytest tests -q
```

## Publish (keyless, tag-gated)

1. Owner sets the version in BOTH `pyproject.toml` and `Cargo.toml`.
2. PR, merge to main (the release workflow must exist on the default
   branch for trusted publishing to authenticate).
3. Owner pushes the tag `kotoshu-v<version>` (this repository's existing
   convention; the 0.1.0 release used it).
4. `release.yml` builds the full matrix + sdist (each wheel smoke-tested
   first), then publishes everything with `pypa/gh-action-pypi-publish`
   under `id-token: write`, attestations on. No token secret exists to
   leak.

Never publish a version that has ever been published (PyPI forbids
re-uploads even after yanking); never publish outside the tagged
workflow without the owner saying so.

## Trusted-publisher registration

The PyPI `kotoshu` project's publisher already points at this repository
and workflow (`kotoshu/kotoshu-py`, `release.yml`, environment blank) from
the 0.1.0 release, so no registration change is needed for the merged
package as long as this workflow file keeps its name and location.
