// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-mintstick — SigmaOS mintstick component SigmaOS-native component
//!
//! Ordered execution plan: validated steps executed fail-fast, first error aborts.
//! Principles: single responsibility, fail-fast, defensive programming,
//! component isolation, stable API, deterministic tests.

#![forbid(unsafe_code)]

use std::fmt;
/// Errors for `PlanError` operations. Fail-fast: invalid input is rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    /// Plan step description must not be empty
    EmptyStep,
    /// Cannot run an empty plan
    EmptyPlan,
    /// A plan step failed during execution
    StepFailed(String),
}

impl fmt::Display for PlanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyStep => write!(f, "plan step description must not be empty"),
            Self::EmptyPlan => write!(f, "cannot run an empty plan"),
            Self::StepFailed(x) => write!(f, "a plan step failed during execution: {x}"),
        }
    }
}

impl std::error::Error for PlanError {}

/// An ordered list of steps forming an executable plan.
#[derive(Debug, Default)]
pub struct Plan {
    steps: Vec<String>,
}

impl Plan {
    /// Empty plan.
    pub fn new() -> Self {
        Self::default()
    }

    /// Append a step; fails on empty description.
    pub fn add_step(&mut self, step: impl Into<String>) -> Result<(), PlanError> {
        let step = step.into();
        if step.trim().is_empty() {
            return Err(PlanError::EmptyStep);
        }
        self.steps.push(step);
        Ok(())
    }

    /// Number of steps.
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    /// Whether the plan has no steps.
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// Validate the plan is non-empty.
    pub fn validate(&self) -> Result<(), PlanError> {
        if self.steps.is_empty() {
            Err(PlanError::EmptyPlan)
        } else {
            Ok(())
        }
    }

    /// Execute steps in order via `exec`; first failure aborts and is
    /// wrapped in `StepFailed`. Returns the list of completed step names.
    pub fn run<F>(&self, mut exec: F) -> Result<Vec<String>, PlanError>
    where
        F: FnMut(&str) -> Result<(), String>,
    {
        self.validate()?;
        let mut done = Vec::with_capacity(self.steps.len());
        for step in &self.steps {
            exec(step).map_err(|e| PlanError::StepFailed(format!("{step}: {e}")))?;
            done.push(step.clone());
        }
        Ok(done)
    }

    /// Step descriptions in order.
    pub fn steps(&self) -> &[String] {
        &self.steps
    }

    /// Load a plan from a text file: one step per line, blank lines and
    /// `#` comments ignored. A missing file yields an empty plan.
    pub fn load_from(path: &std::path::Path) -> Result<Self, PlanError> {
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::new()),
            Err(e) => return Err(PlanError::StepFailed(e.to_string())),
        };
        let mut plan = Self::new();
        for (n, line) in text.lines().enumerate() {
            let step = line.trim();
            if step.is_empty() || step.starts_with('#') {
                continue;
            }
            plan.add_step(step)
                .map_err(|_| PlanError::StepFailed(format!("line {}: empty step", n + 1)))?;
        }
        Ok(plan)
    }

    /// Save the plan to a text file, one step per line.
    pub fn save_to(&self, path: &std::path::Path) -> Result<(), PlanError> {
        let mut out = String::new();
        for step in &self.steps {
            out.push_str(step);
            out.push('\n');
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| PlanError::StepFailed(e.to_string()))?;
        }
        std::fs::write(path, out).map_err(|e| PlanError::StepFailed(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan() -> Plan {
        let mut p = Plan::new();
        p.add_step("partition").unwrap();
        p.add_step("install base").unwrap();
        p
    }

    #[test]
    fn run_executes_in_order() {
        let p = plan();
        let done = p.run(|_| Ok(())).unwrap();
        assert_eq!(
            done,
            vec!["partition".to_string(), "install base".to_string()]
        );
    }

    #[test]
    fn failure_aborts_plan() {
        let p = plan();
        let res = p.run(|s| {
            if s == "install base" {
                Err("boom".into())
            } else {
                Ok(())
            }
        });
        assert!(matches!(res, Err(PlanError::StepFailed(_))));
    }

    #[test]
    fn empty_step_rejected() {
        assert!(matches!(
            Plan::new().add_step(" "),
            Err(PlanError::EmptyStep)
        ));
    }

    #[test]
    fn empty_plan_run_fails() {
        assert_eq!(Plan::new().run(|_| Ok(())), Err(PlanError::EmptyPlan));
    }
}

/// Backwards-compatible component handle (kept for existing callers/tests).
#[derive(Debug, Default)]
pub struct Component {
    name: &'static str,
}

impl Component {
    /// Create the component handle.
    pub fn new() -> Self {
        Self {
            name: "SigmaOS Component",
        }
    }

    /// Component name.
    pub fn name(&self) -> &'static str {
        self.name
    }
}

// ---------- USB image writer (mintstick) ----------

/// Errors raised by image inspection and write planning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteError {
    /// Filesystem or device probe failure.
    Io(String),
    /// Image is not a recognizable ISO9660 image.
    NotIso(String),
    /// Device is smaller than the image.
    DeviceTooSmall {
        /// Device path.
        device: String,
        /// Device size in bytes.
        device_bytes: u64,
        /// Required image size in bytes.
        image_bytes: u64,
    },
    /// Device (or a filesystem on it) is currently mounted.
    MountedDevice(String),
    /// Device path is not a block device or regular file.
    NotBlockDevice(String),
    /// Device path is missing or unreadable.
    MissingDevice(String),
    /// Refusing to write to a path that looks like the running system.
    SystemDevice(String),
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(m) => write!(f, "io error: {m}"),
            Self::NotIso(m) => write!(f, "not an ISO9660 image: {m}"),
            Self::DeviceTooSmall {
                device,
                device_bytes,
                image_bytes,
            } => write!(
                f,
                "device {device} too small: {device_bytes} < {image_bytes} bytes"
            ),
            Self::MountedDevice(d) => write!(f, "device {d} is mounted"),
            Self::NotBlockDevice(d) => write!(f, "{d} is not a block device"),
            Self::MissingDevice(d) => write!(f, "device {d} not found"),
            Self::SystemDevice(d) => write!(f, "refusing to write system device {d}"),
        }
    }
}

impl std::error::Error for WriteError {}

/// ISO9660 primary volume descriptor facts.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct IsoInfo {
    /// Whether the "CD001" magic was found at sector 16.
    pub is_iso9660: bool,
    /// Volume identifier (32-byte field, space-trimmed).
    pub volume_id: String,
    /// Volume space size in 2048-byte sectors.
    pub volume_sectors: u64,
    /// Total image file size in bytes.
    pub image_bytes: u64,
}

const ISO_SECTOR: u64 = 2048;
const PVD_OFFSET: u64 = 16 * ISO_SECTOR;

/// Read ISO9660 primary volume descriptor fields from `path`.
pub fn inspect_image(path: &std::path::Path) -> Result<IsoInfo, WriteError> {
    let mut f = std::fs::File::open(path)
        .map_err(|e| WriteError::Io(format!("{}: {e}", path.display())))?;
    use std::io::{Read, Seek, SeekFrom};
    let image_bytes = f
        .metadata()
        .map_err(|e| WriteError::Io(format!("{}: {e}", path.display())))?
        .len();
    let mut pvd = [0u8; 2048];
    if image_bytes < PVD_OFFSET + ISO_SECTOR {
        return Ok(IsoInfo {
            is_iso9660: false,
            volume_id: String::new(),
            volume_sectors: 0,
            image_bytes,
        });
    }
    f.seek(SeekFrom::Start(PVD_OFFSET))
        .map_err(|e| WriteError::Io(e.to_string()))?;
    f.read_exact(&mut pvd)
        .map_err(|e| WriteError::Io(e.to_string()))?;
    let is_iso9660 = &pvd[1..6] == b"CD001";
    let volume_id = String::from_utf8_lossy(&pvd[40..72])
        .trim_end_matches('\0')
        .trim()
        .to_string();
    // Both-endian 733 (little-endian at offset 80, big-endian at 84);
    // the little-endian copy is authoritative for our purposes.
    let volume_sectors = u32::from_le_bytes([pvd[80], pvd[81], pvd[82], pvd[83]]) as u64;
    Ok(IsoInfo {
        is_iso9660,
        volume_id,
        volume_sectors,
        image_bytes,
    })
}

/// Facts about a write target gathered from the live system.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct DeviceInfo {
    /// Device path as given.
    pub path: String,
    /// Size in bytes (blockdev for real devices, file length for files).
    pub size_bytes: u64,
    /// Whether the path is a block device.
    pub is_block_device: bool,
    /// Whether the device itself appears as a mount source.
    pub mounted: bool,
    /// Whether any mounted filesystem lives on this device or a
    /// partition of it (path prefix match on `/proc/mounts` sources).
    pub has_mounted_children: bool,
}

/// Parse `/proc/mounts`-format text into (source, target) pairs.
pub fn parse_mounts(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            let src = it.next()?;
            let tgt = it.next()?;
            Some((src.to_string(), tgt.to_string()))
        })
        .collect()
}

/// Probe `path` as a write target.
///
/// Accepts block devices and regular files (regular files exist for
/// testing with image files as fake devices). Gathers size via
/// `blockdev --getsize64` for block devices, file length otherwise, and
/// mount state from `/proc/mounts`.
pub fn probe_device(path: &std::path::Path) -> Result<DeviceInfo, WriteError> {
    use std::os::unix::fs::FileTypeExt;
    let meta = std::fs::metadata(path)
        .map_err(|_| WriteError::MissingDevice(path.display().to_string()))?;
    let ft = meta.file_type();
    let is_block = ft.is_block_device();
    let is_file = ft.is_file();
    if !is_block && !is_file {
        return Err(WriteError::NotBlockDevice(path.display().to_string()));
    }

    let size_bytes = if is_block {
        // blockdev reports bytes; fall back to sysfs size (512-byte
        // sectors) if unavailable.
        let out = std::process::Command::new("blockdev")
            .args(["--getsize64", path.to_str().unwrap_or_default()])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| {
                String::from_utf8_lossy(&o.stdout)
                    .trim()
                    .parse::<u64>()
                    .ok()
            });
        match out {
            Some(n) => n,
            None => {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let sectors = std::fs::read_to_string(format!("/sys/block/{name}/size"))
                    .ok()
                    .and_then(|s| s.trim().parse::<u64>().ok());
                sectors.map(|s| s * 512).unwrap_or(0)
            }
        }
    } else {
        meta.len()
    };

    let pstr = path.to_string_lossy().into_owned();
    let mounts = std::fs::read_to_string("/proc/mounts").unwrap_or_default();
    let sources: Vec<String> = parse_mounts(&mounts).into_iter().map(|(s, _)| s).collect();
    // Mounted if the device itself is a source, or a partition of it is
    // (source starts with "<dev><digit>" or "<dev>p<digit>"), or the
    // device is a partition of a mounted whole disk.
    let dev_is_mounted = sources.iter().any(|s| s == &pstr);
    // "/dev/sda1" or "/dev/mmcblk0p1" mounted while probing "/dev/sda" or
    // "/dev/mmcblk0".
    let children_mounted = sources.iter().any(|s| match s.strip_prefix(&pstr) {
        Some(rest) if !rest.is_empty() => {
            let mut ch = rest.chars();
            match ch.next() {
                Some(c) if c.is_ascii_digit() => true,
                Some('p') => ch.next().map(|c| c.is_ascii_digit()).unwrap_or(false),
                _ => false,
            }
        }
        _ => false,
    });
    let parent_mounted = sources.iter().any(|s| {
        // Device is a partition; its parent disk may be mounted via
        // another partition — detect by stripping trailing digits/pN.
        let base = pstr.trim_end_matches(|c: char| c.is_ascii_digit() || c == 'p');
        base.len() < pstr.len() && s.starts_with(base)
    });

    Ok(DeviceInfo {
        path: pstr,
        size_bytes,
        is_block_device: is_block,
        mounted: dev_is_mounted || children_mounted,
        has_mounted_children: children_mounted || parent_mounted,
    })
}

/// A validated, ready-to-preview write plan.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct WritePlan {
    /// Image file path.
    pub image: String,
    /// Target device path.
    pub device: String,
    /// Image size in bytes.
    pub image_bytes: u64,
    /// Device size in bytes.
    pub device_bytes: u64,
    /// Whether the image passed ISO9660 inspection.
    pub is_iso9660: bool,
    /// `dd` argument vector for the write.
    pub dd_args: Vec<String>,
}

/// Build a validated write plan for `image` → `device`.
///
/// Refuses: non-ISO images (unless `allow_non_iso`), undersized devices,
/// mounted devices, non-block/non-file targets, and obvious system
/// devices (paths under `/`, `/boot`, or the device backing `/`).
pub fn plan_write(
    image: &std::path::Path,
    device: &std::path::Path,
    allow_non_iso: bool,
) -> Result<WritePlan, WriteError> {
    let info = inspect_image(image)?;
    if !info.is_iso9660 && !allow_non_iso {
        return Err(WriteError::NotIso(image.display().to_string()));
    }
    let dev = probe_device(device)?;
    // System-device guard: never write to /, /boot, or a device whose
    // mount target is / (i.e. the running root disk).
    let mounts = std::fs::read_to_string("/proc/mounts").unwrap_or_default();
    for (src, tgt) in parse_mounts(&mounts) {
        if tgt == "/" && (src == dev.path || dev.path.starts_with(&format!("{src}p"))) {
            return Err(WriteError::SystemDevice(dev.path.clone()));
        }
    }
    if dev.mounted || dev.has_mounted_children {
        return Err(WriteError::MountedDevice(dev.path.clone()));
    }
    if dev.size_bytes > 0 && info.image_bytes > dev.size_bytes {
        return Err(WriteError::DeviceTooSmall {
            device: dev.path.clone(),
            device_bytes: dev.size_bytes,
            image_bytes: info.image_bytes,
        });
    }
    let dd_args = vec![
        format!("if={}", image.display()),
        format!("of={}", device.display()),
        format!("bs={ISO_SECTOR}"),
        "conv=fsync".to_string(),
        "status=progress".to_string(),
    ];
    Ok(WritePlan {
        image: image.display().to_string(),
        device: dev.path,
        image_bytes: info.image_bytes,
        device_bytes: dev.size_bytes,
        is_iso9660: info.is_iso9660,
        dd_args,
    })
}

/// Human-readable preview of the write plan.
pub fn preview(plan: &WritePlan) -> String {
    let mut s = format!(
        "image:  {} ({} bytes, iso9660={})\n\
         device: {} ({} bytes)\n\
         command: dd {}\n",
        plan.image,
        plan.image_bytes,
        plan.is_iso9660,
        plan.device,
        plan.device_bytes,
        plan.dd_args.join(" ")
    );
    s.push_str("WARNING: this destroys all data on the device.\n");
    s
}

/// Execute the plan via `dd`. Caller must have obtained explicit user
/// confirmation — this function performs no prompting.
pub fn execute(plan: &WritePlan) -> Result<(), WriteError> {
    let status = std::process::Command::new("dd")
        .args(&plan.dd_args)
        .status()
        .map_err(|e| WriteError::Io(format!("dd: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(WriteError::Io(format!("dd exited with {status}")))
    }
}

#[cfg(test)]
mod write_tests {
    use super::*;

    fn make_iso(dir: &std::path::Path) -> std::path::PathBuf {
        let p = dir.join("test.iso");
        let mut data = vec![0u8; (PVD_OFFSET + ISO_SECTOR) as usize];
        data[PVD_OFFSET as usize + 1..PVD_OFFSET as usize + 6].copy_from_slice(b"CD001");
        let mut vol_id = [0u8; 32];
        vol_id[..9].copy_from_slice(b"SIGMAOS  ");
        data[PVD_OFFSET as usize + 40..PVD_OFFSET as usize + 72].copy_from_slice(&vol_id);
        // volume space size: 10 sectors, both-endian
        data[PVD_OFFSET as usize + 80..PVD_OFFSET as usize + 84]
            .copy_from_slice(&10u32.to_le_bytes());
        data[PVD_OFFSET as usize + 84..PVD_OFFSET as usize + 88]
            .copy_from_slice(&10u32.to_be_bytes());
        std::fs::write(&p, data).unwrap();
        p
    }

    #[test]
    fn inspect_reads_pvd() {
        let dir = tempfile::tempdir().unwrap();
        let iso = make_iso(dir.path());
        let info = inspect_image(&iso).unwrap();
        assert!(info.is_iso9660);
        assert_eq!(info.volume_id, "SIGMAOS");
        assert_eq!(info.volume_sectors, 10);
    }

    #[test]
    fn non_iso_rejected_unless_allowed() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("blob.bin");
        std::fs::write(&f, vec![0u8; 40000]).unwrap();
        let dev = dir.path().join("fake-device");
        std::fs::write(&dev, vec![0u8; 65536]).unwrap();
        assert!(matches!(
            plan_write(&f, &dev, false),
            Err(WriteError::NotIso(_))
        ));
        assert!(plan_write(&f, &dev, true).is_ok());
    }

    #[test]
    fn undersized_device_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let iso = make_iso(dir.path());
        let dev = dir.path().join("tiny");
        std::fs::write(&dev, vec![0u8; 1024]).unwrap();
        assert!(matches!(
            plan_write(&iso, &dev, false),
            Err(WriteError::DeviceTooSmall { .. })
        ));
    }

    #[test]
    fn valid_plan_previews_dd() {
        let dir = tempfile::tempdir().unwrap();
        let iso = make_iso(dir.path());
        let dev = dir.path().join("disk.img");
        std::fs::write(&dev, vec![0u8; 1 << 20]).unwrap();
        let plan = plan_write(&iso, &dev, false).unwrap();
        assert!(plan.is_iso9660);
        let pv = preview(&plan);
        assert!(pv.contains("dd if="));
        assert!(pv.contains("conv=fsync"));
        assert!(pv.contains("WARNING"));
    }

    #[test]
    fn missing_device_fails() {
        let dir = tempfile::tempdir().unwrap();
        let iso = make_iso(dir.path());
        assert!(matches!(
            plan_write(&iso, &dir.path().join("nope"), false),
            Err(WriteError::MissingDevice(_))
        ));
    }

    #[test]
    fn parse_mounts_extracts_pairs() {
        let text = "/dev/sda1 / ext4 rw 0 0\nnone /proc proc rw 0 0\n";
        let m = parse_mounts(text);
        assert_eq!(m[0], ("/dev/sda1".to_string(), "/".to_string()));
        assert_eq!(m[1].1, "/proc");
    }
}
