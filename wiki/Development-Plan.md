# SigmaOS-mintstick — Development Plan

> **Last Updated:** 2027-01-02 · **Domain:** Live Image, Installer, Preseed & First-Run Polish · **Maturity:** `Consolidated`

## 1. Current State & Contract

- **Description:** Live USB writer (mintstick model) - device detection and image-write planning
- **Language / Scope:** `Rust` (2 source files, 783 non-empty LOC, 1 test files)
- **Provides:** `sigmaos-mintstick`
- **Depends On:** `SigmaOS-system`
- **Test Evidence:** cargo test: 12 tests (plan executor + ISO9660 inspect, write-plan validation, mount/system-device guards, CLI); clippy -D warnings and fmt clean; dd write verified byte-identical on fake device

## 2. Open-Source OS Parity Benchmarks

External distributions are referenced strictly as engineering benchmarks; shipped `SigmaOS-mintstick` code and docs remain 100% SigmaOS-branded (`GPL-3.0-or-later`).

- **Fleet Domain Benchmarks:** Debian debian-installer/live-build/mmdebstrap, LMDE/Linux Mint welcome/mintstick/mintlocale, Ubuntu/Pop!_OS HWE & PipeWire, Tails ephemeral /run credentials, MX Linux live persistence.
- **Debian / Stable Baseline:** Debian `live-build`, `mmdebstrap`, `debian-installer` `preseed.cfg`, and `trixie` suite pinning
- **Cross-Distro Inspiration:** Mint `live-installer`/`mintstick`, Pop!_OS `popsicle`/recovery refresh, Bodhi minimal low-RAM, and Kali read-only forensic boot
- **Domain Engineering Rule:** Pin `trixie`, hold live credentials only in volatile `/run`, support UEFI+BIOS dual boot, and default disk writes to `--dry-run`.

## 3. Phased Development Roadmap

### Phase 1 — Active Milestone
- Real-device e2e on USB media (maintainer hardware)

### Phase 2 — Open-Source OS Parity & Hardening
- Verify `--dry-run`, `--json`, and preseed/partition validation tests (including malformed inputs).
- Confirm `make debian-audit` and `SigmaOS-ISO` hygiene checks pass.
- Document QEMU UEFI/BIOS boot-to-install verification evidence in `STATUS.md` and `wiki/`.

### Phase 3 — Fleet Integration & Release Readiness
- Keep `COMPONENT.toml` (`provides`/`depends_on`) and `tools-sigmaos.sh` synced with `SigmaOS/COMPONENTS.toml`.
- Maintain AAA + FIRST unit and `tests/` CLI integration tests (including deterministic failure-path tests).
- Sync `STATUS.md`, `CHANGELOG.md`, and `wiki/` to `origin/main` and `<repo>.wiki.git`.

## 4. Verification Gate

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

## 5. See Also

- [Home](Home.md)
- [README](../README.md) · [STATUS](../STATUS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [Future Plan: Linux & BSD Parity](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Future-Plan-Linux-and-BSD-Parity)
- [Competitor Parity & Gap Matrix](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Competitor-Parity-And-Gap-Matrix)
