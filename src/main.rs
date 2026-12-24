//! SigmaOS-mintstick — ordered execution-plan CLI.
//!
//! Commands:
//!   sigmaos-mintstick add <plan-file> <step> [step...]
//!   sigmaos-mintstick list <plan-file>
//!   sigmaos-mintstick remove <plan-file> <index>
//!   sigmaos-mintstick run <plan-file>
//!   sigmaos-mintstick clear <plan-file>
//!
//! A plan file holds one step per line (`#` comments allowed). `run`
//! executes each step as a shell command via `sh -c`, in order,
//! stopping at the first failure.

#![forbid(unsafe_code)]
#![deny(clippy::all)]

use std::path::PathBuf;
use std::process::ExitCode;

use sigmaos_mintstick::{execute, inspect_image, plan_write, preview, Plan};

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-mintstick: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: sigmaos-mintstick <command>\n\
         \n\
         commands:\n\
         \x20 add <plan-file> <step> [step...]\n\
         \x20 list <plan-file>\n\
         \x20 remove <plan-file> <index>\n\
         \x20 run <plan-file>\n\
         \x20 clear <plan-file>\n\
         \x20 inspect <image>\n\
         \x20 plan-write --image I --device D [--allow-non-iso] [--json]\n\
         \x20 write --image I --device D [--yes] [--allow-non-iso]";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn load(path: &std::path::Path) -> Result<Plan, ExitCode> {
    Plan::load_from(path).map_err(|e| fail(format!("cannot load {}: {e}", path.display())))
}

fn save(plan: &Plan, path: &std::path::Path) -> Result<(), ExitCode> {
    plan.save_to(path)
        .map_err(|e| fail(format!("cannot save {}: {e}", path.display())))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    let Some((cmd, rest)) = args.split_first() else {
        usage();
    };

    match cmd.as_str() {
        "add" => {
            let Some(f) = rest.first() else { usage() };
            let steps = &rest[1..];
            if steps.is_empty() {
                usage();
            }
            let file = PathBuf::from(f);
            let mut plan = match load(&file) {
                Ok(p) => p,
                Err(c) => return c,
            };
            // All remaining args form a single step (quote multi-word
            // commands in the shell).
            if let Err(e) = plan.add_step(steps.join(" ")) {
                return fail(e);
            }
            if let Err(c) = save(&plan, &file) {
                return c;
            }
            println!("{} steps in {}", plan.len(), file.display());
            ExitCode::SUCCESS
        }
        "list" => {
            let Some(f) = rest.first() else { usage() };
            let plan = match load(&PathBuf::from(f)) {
                Ok(p) => p,
                Err(c) => return c,
            };
            for (i, s) in plan.steps().iter().enumerate() {
                println!("{:<4} {}", i + 1, s);
            }
            ExitCode::SUCCESS
        }
        "remove" => {
            let (Some(f), Some(idx)) = (rest.first(), rest.get(1)) else {
                usage()
            };
            let idx: usize = match idx.parse::<usize>() {
                Ok(v) if v > 0 => v - 1,
                _ => return fail("index must be a positive integer"),
            };
            let file = PathBuf::from(f);
            let plan = match load(&file) {
                Ok(p) => p,
                Err(c) => return c,
            };
            if idx >= plan.steps().len() {
                return fail(format!("no step {}", idx + 1));
            }
            let mut kept = Plan::new();
            for (i, s) in plan.steps().iter().enumerate() {
                if i != idx {
                    let _ = kept.add_step(s.clone());
                }
            }
            if let Err(c) = save(&kept, &file) {
                return c;
            }
            println!("{} steps in {}", kept.len(), file.display());
            ExitCode::SUCCESS
        }
        "run" => {
            let Some(f) = rest.first() else { usage() };
            let file = PathBuf::from(f);
            let plan = match load(&file) {
                Ok(p) => p,
                Err(c) => return c,
            };
            if let Err(e) = plan.validate() {
                return fail(e);
            }
            let total = plan.len();
            let mut i = 0usize;
            let result = plan.run(|step| {
                i += 1;
                println!("[{i}/{total}] {step}");
                let status = std::process::Command::new("sh")
                    .arg("-c")
                    .arg(step)
                    .status()
                    .map_err(|e| e.to_string())?;
                if status.success() {
                    Ok(())
                } else {
                    Err(status.to_string())
                }
            });
            match result {
                Ok(done) => {
                    println!("completed {} steps", done.len());
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "clear" => {
            let Some(f) = rest.first() else { usage() };
            let file = PathBuf::from(f);
            if let Err(e) = Plan::new().save_to(&file) {
                return fail(format!("cannot save: {e}"));
            }
            println!("cleared {}", file.display());
            ExitCode::SUCCESS
        }
        "inspect" => {
            let Some(img) = rest.first() else { usage() };
            match inspect_image(&PathBuf::from(img)) {
                Ok(info) => {
                    println!("iso9660: {}", info.is_iso9660);
                    println!("volume id: {}", info.volume_id);
                    println!("volume sectors: {}", info.volume_sectors);
                    println!("image bytes: {}", info.image_bytes);
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "plan-write" | "write" => {
            let mut image: Option<PathBuf> = None;
            let mut device: Option<PathBuf> = None;
            let mut allow_non_iso = false;
            let mut json = false;
            let mut yes = false;
            let mut i = 0usize;
            while i < rest.len() {
                match rest[i].as_str() {
                    "--image" => {
                        i += 1;
                        image = rest.get(i).map(PathBuf::from);
                    }
                    "--device" => {
                        i += 1;
                        device = rest.get(i).map(PathBuf::from);
                    }
                    "--allow-non-iso" => allow_non_iso = true,
                    "--json" => json = true,
                    "--yes" => yes = true,
                    other => return fail(format!("unknown flag '{other}'")),
                }
                i += 1;
            }
            let (Some(img), Some(dev)) = (image, device) else {
                usage();
            };
            let plan = match plan_write(&img, &dev, allow_non_iso) {
                Ok(p) => p,
                Err(e) => return fail(e),
            };
            if cmd == "plan-write" {
                if json {
                    match serde_json::to_string_pretty(&plan) {
                        Ok(s) => println!("{s}"),
                        Err(e) => return fail(e),
                    }
                } else {
                    print!("{}", preview(&plan));
                }
                return ExitCode::SUCCESS;
            }
            // write: preview always; execute only with --yes.
            print!("{}", preview(&plan));
            if !yes {
                eprintln!("aborted: re-run with --yes to write to {}", plan.device);
                return ExitCode::FAILURE;
            }
            match execute(&plan) {
                Ok(()) => {
                    println!("write complete");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        _ => usage(),
    }
}
