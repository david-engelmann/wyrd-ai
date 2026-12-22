//! The wyrd command line tool.
//!
//! Usage:
//!   wyrd sha256 <file>
//!   wyrd seal <experiment> <spec-version> <generator-version> <seed> <file>...
//!   wyrd verify <manifest-file> <directory>
//!   wyrd doctor [--root <path>]
//!   wyrd smoke [--out <dir>]
//!   wyrd publish-board <out-dir> [--root <path>]
//!   wyrd pre001-pack <raw-dir> <artifact-dir>
//!   wyrd pre001-ladder <artifact-dir> <out-dir>
//!   wyrd pre001-run-one <artifact-dir> <out-dir> <arm P|S> <dose> <seed>
//!   wyrd pre001-rehearse <artifact-dir> <out-dir> <training-steps>
//!   wyrd pre001-diagnose <ladder-dir>
//!   wyrd pre001-analyze <ladder-dir>

mod diagnose;
mod ops;
mod pack;
mod pre001;

use std::path::Path;
use std::process::ExitCode;
use wyrd_core::seal::{parse_manifest, seal, verify, SealFile};
use wyrd_core::sha256::sha256_hex;

const USAGE: &str = "\
usage: wyrd <command> [args]

commands:
  sha256 <file>
  seal <experiment> <spec-version> <generator-version> <seed> <file>...
  verify <manifest-file> <directory>
  doctor [--root <path>]
  smoke [--out <dir>]
  publish-board <out-dir> [--root <path>]
  pre001-pack <raw-dir> <artifact-dir>
  pre001-ladder <artifact-dir> <out-dir>
  pre001-run-one <artifact-dir> <out-dir> <arm P|S> <dose> <seed>
  pre001-rehearse <artifact-dir> <out-dir> <training-steps>
  pre001-diagnose <ladder-dir>
  pre001-analyze <ladder-dir>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("wyrd: {msg}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let Some(cmd) = args.first().map(String::as_str) else {
        return Err(USAGE.into());
    };
    match cmd {
        "help" | "--help" | "-h" => {
            println!("{USAGE}");
            Ok(())
        }
        "--version" | "-V" => {
            println!("wyrd {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "sha256" => {
            let path = args.get(1).ok_or("usage: wyrd sha256 <file>")?;
            let bytes = std::fs::read(path).map_err(|e| format!("cannot read {path}: {e}"))?;
            println!("{}", sha256_hex(&bytes));
            Ok(())
        }
        "seal" => {
            if args.len() < 6 {
                return Err(
                    "usage: wyrd seal <experiment> <spec-version> <generator-version> <seed> <file>..."
                        .into(),
                );
            }
            let seed: u64 = args[4]
                .parse()
                .map_err(|_| format!("seed is not a number: {}", args[4]))?;
            let mut files = Vec::new();
            for path in &args[5..] {
                let bytes = std::fs::read(path).map_err(|e| format!("cannot read {path}: {e}"))?;
                let name = Path::new(path)
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .ok_or_else(|| format!("path has no file name: {path}"))?;
                files.push(SealFile { name, bytes });
            }
            let manifest = seal(&args[1], &args[2], &args[3], seed, &files);
            println!(
                "{}manifest_sha256={}",
                manifest.canonical(),
                manifest.hash()
            );
            Ok(())
        }
        "verify" => {
            if args.len() != 3 {
                return Err("usage: wyrd verify <manifest-file> <directory>".into());
            }
            let text = std::fs::read_to_string(&args[1])
                .map_err(|e| format!("cannot read {}: {e}", args[1]))?;
            let manifest = parse_manifest(&text)?;
            let mut files = Vec::new();
            for name in manifest.file_hashes.keys() {
                let path = Path::new(&args[2]).join(name);
                let bytes = std::fs::read(&path)
                    .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
                files.push(SealFile {
                    name: name.clone(),
                    bytes,
                });
            }
            verify(&manifest, &files).map_err(|e| e.to_string())?;
            println!(
                "seal verified for {} ({} file(s), seed {})",
                manifest.experiment,
                manifest.file_hashes.len(),
                manifest.seed
            );
            Ok(())
        }
        "doctor" => {
            let root = if args.len() == 1 {
                Path::new(".")
            } else if args.len() == 3 && args[1] == "--root" {
                Path::new(&args[2])
            } else {
                return Err("usage: wyrd doctor [--root <path>]".into());
            };
            ops::doctor(root)
        }
        "smoke" => {
            let out = if args.len() == 1 {
                None
            } else if args.len() == 3 && args[1] == "--out" {
                Some(Path::new(&args[2]))
            } else {
                return Err("usage: wyrd smoke [--out <dir>]".into());
            };
            ops::smoke(out)
        }
        "publish-board" => {
            if args.len() == 2 {
                ops::publish_board(Path::new(&args[1]), Path::new("."))
            } else if args.len() == 4 && args[2] == "--root" {
                ops::publish_board(Path::new(&args[1]), Path::new(&args[3]))
            } else {
                Err("usage: wyrd publish-board <out-dir> [--root <path>]".into())
            }
        }
        "pre001-pack" => {
            if args.len() != 3 {
                return Err("usage: wyrd pre001-pack <raw-dir> <artifact-dir>".into());
            }
            pack::pack(Path::new(&args[1]), Path::new(&args[2]))
        }
        "pre001-ladder" => {
            if args.len() != 3 {
                return Err("usage: wyrd pre001-ladder <artifact-dir> <out-dir>".into());
            }
            pre001::ladder(Path::new(&args[1]), Path::new(&args[2]))
        }
        "pre001-run-one" => {
            if args.len() != 6 {
                return Err(
                    "usage: wyrd pre001-run-one <artifact-dir> <out-dir> <arm P|S> <dose> <seed>"
                        .into(),
                );
            }
            let arm = args[3].chars().next().ok_or("arm must be P or S")?;
            if arm != 'P' && arm != 'S' {
                return Err(format!("arm must be P or S, got {arm}"));
            }
            let dose: usize = args[4]
                .parse()
                .map_err(|_| format!("dose is not a number: {}", args[4]))?;
            let seed: u64 = args[5]
                .parse()
                .map_err(|_| format!("seed is not a number: {}", args[5]))?;
            let dir = pre001::run_one(Path::new(&args[1]), Path::new(&args[2]), arm, dose, seed)?;
            println!("run complete: {}", dir.display());
            Ok(())
        }
        "pre001-rehearse" => {
            if args.len() != 4 {
                return Err(
                    "usage: wyrd pre001-rehearse <artifact-dir> <out-dir> <training-steps>".into(),
                );
            }
            let steps: usize = args[3]
                .parse()
                .map_err(|_| format!("steps is not a number: {}", args[3]))?;
            pre001::rehearse(Path::new(&args[1]), Path::new(&args[2]), steps)
        }
        "pre001-diagnose" => {
            if args.len() != 2 {
                return Err("usage: wyrd pre001-diagnose <ladder-dir>".into());
            }
            let items = diagnose::diagnose_dir(Path::new(&args[1]))?;
            print!("{}", diagnose::render_diagnosis_report(&items));
            Ok(())
        }
        "pre001-analyze" => {
            if args.len() != 2 {
                return Err("usage: wyrd pre001-analyze <ladder-dir>".into());
            }
            let report = diagnose::analyze_ladder(Path::new(&args[1]))?;
            print!("{report}");
            Ok(())
        }
        other => Err(format!("unknown command: {other}\n\n{USAGE}")),
    }
}
