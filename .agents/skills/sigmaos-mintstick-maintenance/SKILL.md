---
name: sigmaos-mintstick-maintenance
description: "Maintain SigmaOS-mintstick (system): Mint stick component for SigmaOS"
---

# SigmaOS-mintstick Maintenance & Parity Skill

Use this skill whenever modifying `SigmaOS-mintstick` code, manifests, tests, or documentation.

## 1. Current Component Status (Observed)

- **Component:** `SigmaOS-mintstick` · **Version:** `0.1.0` · **Category:** `system` · **Maturity:** `Implemented`
- **Primary Language:** `Rust` · **Source Files:** 2 (332 non-empty LOC) · **Dedicated Test Files:** 1
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes
- **Provides:** `component`
- **Depends On:** `SigmaOS-system`
- **Test Evidence:** Compiles and passes AAA unit tests
- **Next Milestone:** Hardware and runtime integration

## 2. Source of Truth

- `COMPONENT.toml`: component contract (`provides`, `depends_on`), version, and maturity.
- `STATUS.md` & `wiki/`: current working status, connections, and dated roadmap.
- `tools-sigmaos.sh`: fleet interconnect hook.
- Key source files: `src/lib.rs`, `src/main.rs`

## 3. Domain Rules & Open-Source OS Parity (Live Image, Installer, Preseed & First-Run Polish)

- **Competitor Parity Benchmarks (Internal Reference Only):** Debian debian-installer/live-build/mmdebstrap, LMDE/Linux Mint welcome/mintstick/mintlocale, Ubuntu/Pop!_OS HWE & PipeWire, Tails ephemeral /run credentials, MX Linux live persistence.
- **SigmaOS Core Mandates:**
  - **No Demo & No Stub:** ship real, tested code; never leave `todo!()` or dummy outputs.
  - **SigmaOS Identity Only:** never leak upstream/external project names into shipped code, comments, or UI. Maintain `GPL-3.0-or-later`.
  - **SOLID, GRASP & Systems Discipline:** Single Responsibility, Interface Segregation, Separation of Mechanism & Policy, Fail-Fast, Secure Defaults, DRY/KISS/YAGNI.
  - **Git & Security Hygiene:** single `main` branch (feature branches only for isolated tests, merged after passing), zero hardcoded secrets, no stale tags/releases.
- **Domain-Specific Rules:**
  - Pin named suites (`trixie`, never floating `stable`), record `SOURCE_DATE_EPOCH`, and validate image contents offline before ISO assembly.
  - Default destructive disk/partition/flash operations to `--dry-run`; require explicit confirmation (`--destructive --confirm-disk DEV`).
  - Support UEFI + BIOS dual-mode boot, LUKS2 encryption, and declarative unattended preseed (`PreseedConfig`) without copying live credentials to installed targets.
  - Hold per-boot live credentials in volatile `/run` only, disable SSH password auth, and ship PipeWire + WirePlumber audio defaults.

## 4. Known Gaps & Competitor Parity Checklist

- [ ] Verify `--dry-run`, `--json`, and preseed/partition validation tests (including malformed inputs).
- [ ] Confirm `make debian-audit` and `SigmaOS-ISO` hygiene checks pass.
- [ ] Document QEMU UEFI/BIOS boot-to-install verification evidence in `STATUS.md` and `wiki/`.

## 5. Mandatory Verification Gate

Run these checks before committing or marking any change done (never report a check as passing unless run on the final tree):

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

When `[contract]` (`provides` or `depends_on`) changes, also run `make verify` in `SigmaOS`.
