# SigmaOS-mintstick — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-mintstick` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** Live USB writer (mintstick model) - device detection and image-write planning
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `SigmaOS-mintstick` · Version `0.1.0` · Kind `image_writer` · Category `Utilities`
- **Declared Maturity:** `Implemented` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** No
- **Test Evidence:** Compiles and passes AAA unit tests
- **Next Milestone:** Hardware and runtime integration
- **Primary Language & Build:** `Rust` (`Cargo.toml`)
- **Codebase Footprint:** 4 source file(s), 408 non-empty LOC, 1 dedicated test file(s), Unit/Inline Tests: Yes
- **Rust Safety Guard:** Yes (`#![forbid(unsafe_code)]` present)
- **CI Workflows:** `ci.yml`, `component-ci.yml`, `repository-hygiene.yml`, `rust-validation.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-mintstick.git` · Last Commit: `dddd31a (2026-12-08) docs: add See Also links from declared contract deps` · Dirty Paths: 2

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** sigmaos-mintstick
- **Consolidation / Suite Status:** Standalone (not part of a consolidated suite in `CONSOLIDATION.toml`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Registered
- **GitHub Wiki Staging (`wiki/`):** Present (WARNING: contains unreplaced `$comp` placeholder)
- **Reverse Dependents (0):** None
- **Declared Dependencies (1, 0 unresolved):**
- `SigmaOS-system` -> Resolved to sibling `SigmaOS-system` (Maturity: `Implemented`, LOC: 535)

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only — never reference upstream/external project names in shipped code or UI.
- **Verification Gate:** Before marking any change done:
  - Enforce `#![forbid(unsafe_code)]` in crate root (`src/lib.rs` / `src/main.rs`).
  - Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test`.
- **Testing Standard (AAA + FIRST):** Write Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert, including deterministic failure-path tests.
- **Security & Git Hygiene:** Single `main` branch (feature branches only for tested work, merged after tests pass). Never commit secrets/keys/tokens; use env vars or SigmaOS secret manager. Maintain `GPL-3.0-or-later` licensing and SOLID/DRY/KISS/YAGNI principles.
- **Registry Sync:** Keep `COMPONENT.toml` truthful and run `make verify` in `SigmaOS` when changing `[contract]` `provides` or `depends_on`.

### 3.2 Domain-Specific Rules (Office Suite, Documents, Spreadsheets & Publishing)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** LibreOffice & ONLYOFFICE (ODF/OOXML document models); Typst & Pandoc (incremental layout & AST format conversion); Thunderbird / CalDAV-IMAP (local-first mail & calendar sync).

- Keep the document AST/model strictly decoupled from rendering and export backends (PDF/HTML/ODF/OOXML).
- Follow SigmaOS offline-first, zero-CDN web/app standards: bundle all fonts, icons, and scripts locally.
- Maintain deterministic round-trip import/export tests so formatting and formulas never silently drop data.
- Protect against zip-bombs, XXE, and malformed embedded macros when parsing external documents.

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [ ] Replace `$comp` template placeholders in `wiki/` and sync to the SigmaOS GitHub Wiki.
- [ ] Deliver declared next milestone: Hardware and runtime integration.

### 4.2 Architecture & Feature Roadmap (Office Suite, Documents, Spreadsheets & Publishing)

1. Decouple canonical document AST from ODF/OOXML/PDF/Markdown renderers with round-trip fidelity tests (Typst/Pandoc pattern).
2. Ensure 100% offline-first local asset bundling (zero CDN) and sandboxed parsing for untrusted documents.
3. Integrate unified suite IPC with `SigmaOS-office` for seamless cross-app linking.

### Debian-Track Readiness (Debian/Mint-style stability)

`mintstick` targets the Mint userland, which is Debian/Ubuntu-based — the
SigmaOS Debian trixie edition is its primary runtime:

1. **Runtime verification** — exercise the component inside the trixie
   live image (`debian-live-build.yml` QEMU boot) and the installer e2e
   (`debian-installer-e2e.yml`) before claiming Debian-track support.
2. **Packaging** — **done 2026-12-24:** `scripts/build-deb.sh` packs
   `sigmaos_mintstick` into a `trixie-sigmaos` `.deb`; the package is in
   `sigmaos-base`'s `Depends` and covered by pkgs-deb lintian/smoke/
   piuparts CI. Archive ingestion still requires the maintainer signing
   key (`SIGMAOS_DEB_SIGN_KEY` from CI secrets, never committed).
3. **Parity upkeep** — track Debian `stable`/Mint point releases;
   document divergences from the Mint/Ubuntu behaviour being mirrored.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Consolidated`
- **Next milestone:** Real-device e2e on USB media (maintainer hardware)
- **Test evidence:** cargo test: 12 tests (plan executor + ISO9660 inspect, write-plan validation, mount/system-device guards, CLI); clippy -D warnings and fmt clean; dd write verified byte-identical on fake device
- Declared next milestone: Real-device e2e on USB media (maintainer hardware)
- Verify declared maturity against `cargo test` evidence in STATUS.md; close any gap before claiming a higher tier.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
