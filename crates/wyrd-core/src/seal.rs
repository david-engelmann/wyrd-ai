//! Sealing, per charter section 5.
//!
//! A seal freezes an experiment's spec, case set, and poison set under a
//! hashed manifest. The manifest here is a canonical text form (one
//! `key=value` line per field, keys sorted, file entries as
//! `file:<name>=<sha256>`, and optional artifact classes as
//! `class:<name>=deterministic|recorded`) so its hash does not depend on
//! a serialiser's whitespace choices. Verification recomputes every file
//! hash and the manifest hash; any mismatch means the sealed set changed,
//! and a run over changed cases is void by charter, not by preference.

use crate::sha256::sha256_hex;
use std::collections::BTreeMap;
use std::path::Path;

/// Artifact reproducibility class per charter section 4.
///
/// Deterministic artifacts regenerate byte-for-byte from generator version
/// and seed. Recorded artifacts come from live model outputs and are
/// frozen by hash without promising regeneration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactClass {
    Deterministic,
    Recorded,
}

impl ArtifactClass {
    pub fn as_str(&self) -> &'static str {
        match self {
            ArtifactClass::Deterministic => "deterministic",
            ArtifactClass::Recorded => "recorded",
        }
    }

    pub fn parse(s: &str) -> Result<ArtifactClass, String> {
        match s {
            "deterministic" => Ok(ArtifactClass::Deterministic),
            "recorded" => Ok(ArtifactClass::Recorded),
            other => Err(format!("unknown artifact class: {other}")),
        }
    }
}

/// A named file taking part in a seal, with its exact bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SealFile {
    pub name: String,
    pub bytes: Vec<u8>,
}

/// A sealed manifest: experiment metadata plus per-file hashes and
/// optional artifact classes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub experiment: String,
    pub spec_version: String,
    pub generator_version: String,
    pub seed: u64,
    pub file_hashes: BTreeMap<String, String>,
    pub artifact_classes: BTreeMap<String, ArtifactClass>,
}

impl Manifest {
    /// Canonical text form. This exact string is what gets hashed, and it
    /// is also what gets stored beside the sealed files, so a reader can
    /// audit a seal with nothing but a hash tool.
    ///
    /// Legacy manifests with empty `artifact_classes` omit `class:*` lines
    /// so their hashes stay byte-for-byte stable.
    pub fn canonical(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("experiment={}\n", self.experiment));
        out.push_str(&format!("spec_version={}\n", self.spec_version));
        out.push_str(&format!("generator_version={}\n", self.generator_version));
        out.push_str(&format!("seed={}\n", self.seed));
        for (name, class) in &self.artifact_classes {
            out.push_str(&format!("class:{name}={}\n", class.as_str()));
        }
        for (name, hash) in &self.file_hashes {
            out.push_str(&format!("file:{name}={hash}\n"));
        }
        out
    }

    /// Hash of the canonical form.
    pub fn hash(&self) -> String {
        sha256_hex(self.canonical().as_bytes())
    }
}

/// Seals a set of files under the given metadata (legacy unclassified form).
pub fn seal(
    experiment: &str,
    spec_version: &str,
    generator_version: &str,
    seed: u64,
    files: &[SealFile],
) -> Manifest {
    let mut file_hashes = BTreeMap::new();
    for f in files {
        file_hashes.insert(f.name.clone(), sha256_hex(&f.bytes));
    }
    Manifest {
        experiment: experiment.to_string(),
        spec_version: spec_version.to_string(),
        generator_version: generator_version.to_string(),
        seed,
        file_hashes,
        artifact_classes: BTreeMap::new(),
    }
}

/// Seals a set of files with explicit [`ArtifactClass`] labels per charter
/// section 4.
pub fn seal_classified(
    experiment: &str,
    spec_version: &str,
    generator_version: &str,
    seed: u64,
    files: &[(SealFile, ArtifactClass)],
) -> Manifest {
    let mut file_hashes = BTreeMap::new();
    let mut artifact_classes = BTreeMap::new();
    for (f, class) in files {
        file_hashes.insert(f.name.clone(), sha256_hex(&f.bytes));
        artifact_classes.insert(f.name.clone(), *class);
    }
    Manifest {
        experiment: experiment.to_string(),
        spec_version: spec_version.to_string(),
        generator_version: generator_version.to_string(),
        seed,
        file_hashes,
        artifact_classes,
    }
}

/// Parses a manifest from its stored form: the canonical text plus a
/// final `manifest_sha256=` line. The embedded hash is checked against
/// the canonical body before any field is trusted, so a manifest edited
/// after sealing fails here rather than at file comparison time.
pub fn parse_manifest(text: &str) -> Result<Manifest, String> {
    let Some((body, claimed)) = text.rsplit_once("manifest_sha256=") else {
        return Err("manifest has no manifest_sha256 line".into());
    };
    let claimed = claimed.trim();
    if sha256_hex(body.as_bytes()) != claimed {
        return Err("manifest hash does not match its body".into());
    }
    let mut experiment = None;
    let mut spec_version = None;
    let mut generator_version = None;
    let mut seed = None;
    let mut file_hashes = BTreeMap::new();
    let mut artifact_classes = BTreeMap::new();
    for line in body.lines() {
        if let Some((name, hash)) = line.strip_prefix("file:").and_then(|r| r.split_once('=')) {
            file_hashes.insert(name.to_string(), hash.to_string());
        } else if let Some((name, cls)) =
            line.strip_prefix("class:").and_then(|r| r.split_once('='))
        {
            artifact_classes.insert(name.to_string(), ArtifactClass::parse(cls)?);
        } else if let Some((k, v)) = line.split_once('=') {
            match k {
                "experiment" => experiment = Some(v.to_string()),
                "spec_version" => spec_version = Some(v.to_string()),
                "generator_version" => generator_version = Some(v.to_string()),
                "seed" => seed = Some(v.parse().map_err(|_| "seed is not a number".to_string())?),
                other => return Err(format!("unknown manifest field: {other}")),
            }
        } else {
            return Err(format!("malformed manifest line: {line}"));
        }
    }
    Ok(Manifest {
        experiment: experiment.ok_or("manifest missing experiment")?,
        spec_version: spec_version.ok_or("manifest missing spec_version")?,
        generator_version: generator_version.ok_or("manifest missing generator_version")?,
        seed: seed.ok_or("manifest missing seed")?,
        file_hashes,
        artifact_classes,
    })
}

/// Why a verification failed. Every variant is a charter void, not a
/// warning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerifyError {
    MissingFile(String),
    ExtraFile(String),
    HashMismatch(String),
}

impl std::fmt::Display for VerifyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VerifyError::MissingFile(n) => write!(f, "sealed file is missing: {n}"),
            VerifyError::ExtraFile(n) => write!(f, "unsealed extra file present: {n}"),
            VerifyError::HashMismatch(n) => write!(f, "file changed since sealing: {n}"),
        }
    }
}

impl std::error::Error for VerifyError {}

/// Verifies files against a manifest. All files in the manifest must be
/// present with matching hashes, and no extra files may be present.
pub fn verify(manifest: &Manifest, files: &[SealFile]) -> Result<(), VerifyError> {
    let mut seen = std::collections::BTreeSet::new();
    for f in files {
        seen.insert(f.name.clone());
        match manifest.file_hashes.get(&f.name) {
            None => return Err(VerifyError::ExtraFile(f.name.clone())),
            Some(expected) => {
                if &sha256_hex(&f.bytes) != expected {
                    return Err(VerifyError::HashMismatch(f.name.clone()));
                }
            }
        }
    }
    for name in manifest.file_hashes.keys() {
        if !seen.contains(name) {
            return Err(VerifyError::MissingFile(name.clone()));
        }
    }
    Ok(())
}

/// Reads and verifies every file named in `manifest_path` against `dir`.
///
/// When `strict_extra` is true, any regular file in `dir` other than the
/// manifest file itself that is absent from the manifest fails with
/// `ExtraFile`.
pub fn verify_directory(
    manifest_path: &Path,
    dir: &Path,
    strict_extra: bool,
) -> Result<Manifest, String> {
    let text = std::fs::read_to_string(manifest_path)
        .map_err(|e| format!("cannot read {}: {e}", manifest_path.display()))?;
    let manifest = parse_manifest(&text)?;
    let mut files = Vec::new();
    for name in manifest.file_hashes.keys() {
        let path = dir.join(name);
        let bytes =
            std::fs::read(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        files.push(SealFile {
            name: name.clone(),
            bytes,
        });
    }
    if strict_extra {
        let manifest_name = manifest_path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned());
        let entries =
            std::fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if manifest_name.as_deref() == Some(name.as_str()) {
                continue;
            }
            if !manifest.file_hashes.contains_key(&name) {
                return Err(VerifyError::ExtraFile(name).to_string());
            }
        }
    }
    verify(&manifest, &files).map_err(|e| e.to_string())?;
    Ok(manifest)
}
