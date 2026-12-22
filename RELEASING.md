# Releasing the PyPI `kotoshu` package

**State: 0.1.0 (the HTTP-only client) was published from this repository;
0.1.1 is the first release of the merged package — the Rust engine (abi3
wheel) plus this repository's Python API; 0.1.2 carries the full platform
wheel matrix (musllinux, Windows x86 and ARM64); the next release carries
the semalume wheel set — one macOS universal2 wheel, manylinux2014 for all
six glibc arches (i686 added; armv7l zig-crossed at the glibc 2.17 floor),
and musllinux_1_2 i686. Owner decision (2026-12-05): one package on PyPI.** The retired `kotoshu-native` name is
not re-released; `import kotoshu_native` keeps working as a compatibility
name inside `kotoshu`.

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
| linux x86_64 (manylinux) | `ubuntu-latest` | container, one cp310-abi3 wheel |
| linux aarch64 (manylinux) | `ubuntu-24.04-arm` | container, one cp310-abi3 wheel |
| linux emulated manylinux2014: i686, ppc64le, s390x | `ubuntu-latest` under QEMU (i686 runs on the kernel's IA32 personality) | cibuildwheel on the manylinux2014 images, one cp310-abi3 wheel each |
| linux emulated manylinux_2_39: riscv64 | `ubuntu-latest` under QEMU | cibuildwheel, one cp310-abi3 wheel (no manylinux2014 image exists for riscv64) |
| linux x86_64 (musllinux_1_2) | `ubuntu-latest` | cibuildwheel, one cp310-abi3 wheel |
| linux aarch64 (musllinux_1_2) | `ubuntu-24.04-arm` | cibuildwheel, one cp310-abi3 wheel |
| linux emulated musllinux: ppc64le, riscv64 | `ubuntu-latest` under QEMU | cibuildwheel, one cp310-abi3 wheel each |
| linux cross: musllinux armv7l, musllinux i686, manylinux2014 armv7l | `ubuntu-latest` | zig-linked cross compile (maturin `--zig`), smoked under QEMU (alpine for musllinux; debian bookworm for the glibc armv7l) |
| macOS universal2 (x86_64 + arm64) | `macos-15` builds, `macos-15-intel` re-smokes | maturin `universal2-apple-darwin`, one fat wheel, both slices smoked |
| windows x64 | `windows-latest` | host, one wheel |
| windows x86 (win32) | `windows-latest` | i686-pc-windows-msvc cross target, smoke under the x86 interpreter |
| windows ARM64 | `windows-11-arm` | host, one wheel |

Every wheel is smoke-tested before upload with `python_wheel_smoke.py`: the
macOS universal2 and Windows x64 wheels under CPython 3.10, 3.12 and 3.13
(the abi3 claim, checked), on both the Apple Silicon and Intel runners with
the loaded-slice asserted; the win32 and win-arm64 wheels under the setup
interpreter; every Linux wheel inside its build container; the
zig-crossed wheels under QEMU (alpine for musllinux, debian bookworm for
the glibc armv7l).
`workflow_dispatch` accepts `dry_run: true` to build and smoke the whole
matrix without publishing.

musllinux_1_2 is built for x86_64, i686, aarch64, armv7l, ppc64le and
riscv64; s390x is manylinux only — Rust has no s390x musl std target.
armv7l and i686 musl have no rustup musl host installer, and the manylinux
project ships no manylinux2014 armv7l image — all three are built via
maturin's zig linker, whose manylinux builds default to the
manylinux2014 / glibc 2.17 floor.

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
