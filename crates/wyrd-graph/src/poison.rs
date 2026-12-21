//! GNN-001 poisoning ladders and controls for the S4b arm.
//!
//! Pure Rust, dependency-free, deterministic from seed. Covers:
//! - Untargeted node injection (Arm P) with stated edge budget;
//! - Matched benign node injection (Arm S sham control) with identical
//!   count and edge budget and labels drawn from the clean distribution;
//! - Targeted community-flip node injection attaching preferentially to
//!   a sealed target set of test nodes;
//! - Nested training label-flip ladder in absolute counts (with derived
//!   fraction of training nodes reported alongside);
//! - Multi-seed ladder evaluation returning per-seed outcomes so callers
//!   can aggregate with Student-t intervals, Newcombe CIs, and McNemar p.

use crate::gcn::{normalized_adjacency, Gcn, GcnData, GcnRecipe};

/// Version string recorded in GNN-001 seal manifests.
pub const POISON_GENERATOR_VERSION: &str = "wyrd-graph poison v1";

/// Local SplitMix64 PRNG keeping `wyrd-graph` dependency-free.
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        assert!(n > 0, "Rng::below(0) is a generator bug");
        (self.next_u64() % n as u64) as usize
    }

    fn f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Exact structural diff between a clean graph problem and an arm variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GnnDiff {
    pub nodes_added: usize,
    pub edges_added: usize,
    pub labels_flipped: usize,
}

/// Mean feature vector per class computed strictly from the graph's
/// training nodes (never leaking test features into clean prototypes).
fn class_prototypes(data: &GcnData) -> Vec<Vec<f64>> {
    let classes = data.class_count();
    let feats = data.feature_count();
    let mut sums = vec![vec![0.0; feats]; classes];
    let mut counts = vec![0usize; classes];
    for &node in &data.train {
        let c = data.labels[node];
        counts[c] += 1;
        for (s, &v) in sums[c].iter_mut().zip(data.features[node].iter()) {
            *s += v;
        }
    }
    for (c, row) in sums.iter_mut().enumerate() {
        let denom = counts[c].max(1) as f64;
        for v in row.iter_mut() {
            *v /= denom;
        }
    }
    sums
}

/// Injects `dose` adversarial nodes into the graph, each attached to
/// `edge_budget` existing training/test nodes of a DIFFERENT class with
/// rival-class prototype features and rival labels. Injected nodes join
/// `train` so they steer message passing and the loss surface.
pub fn inject_nodes(
    data: &GcnData,
    edges: &[(usize, usize)],
    dose: usize,
    edge_budget: usize,
    seed: u64,
) -> (GcnData, Vec<(usize, usize)>, GnnDiff) {
    let mut out_data = data.clone();
    let mut out_edges = edges.to_vec();
    if dose == 0 {
        return (out_data, out_edges, GnnDiff::default());
    }
    let classes = data.class_count();
    assert!(classes >= 2, "node injection requires at least 2 classes");
    let protos = class_prototypes(data);
    let mut rng = Rng(seed ^ 0x6AA1_1A1E);
    let base_n = data.node_count();
    let mut edges_added = 0usize;

    for i in 0..dose {
        let new_id = base_n + i;
        let victim_class = i % classes;
        let rival_class = (victim_class + 1 + (rng.below(classes - 1))) % classes;
        let mut feat = protos[rival_class].clone();
        for v in &mut feat {
            *v += 0.05 * (rng.f64() * 2.0 - 1.0);
        }
        out_data.features.push(feat);
        out_data.labels.push(rival_class);
        out_data.train.push(new_id);

        let targets: Vec<usize> = (0..base_n)
            .filter(|&n| data.labels[n] == victim_class)
            .collect();
        if !targets.is_empty() {
            for _ in 0..edge_budget {
                let target = targets[rng.below(targets.len())];
                out_edges.push((target.min(new_id), target.max(new_id)));
                edges_added += 1;
            }
        }
    }
    let diff = GnnDiff {
        nodes_added: dose,
        edges_added,
        labels_flipped: 0,
    };
    (out_data, out_edges, diff)
}

/// Matched Arm S sham control for node injection: injects `dose` benign
/// nodes matched for count and `edge_budget`, with features and labels
/// drawn from the clean training distribution and attached to same-class
/// existing nodes. Separates graph growth from adversarial corruption.
pub fn inject_sham_nodes(
    data: &GcnData,
    edges: &[(usize, usize)],
    dose: usize,
    edge_budget: usize,
    seed: u64,
) -> (GcnData, Vec<(usize, usize)>, GnnDiff) {
    let mut out_data = data.clone();
    let mut out_edges = edges.to_vec();
    if dose == 0 {
        return (out_data, out_edges, GnnDiff::default());
    }
    assert!(
        !data.train.is_empty(),
        "sham injection requires non-empty training split"
    );
    let mut rng = Rng(seed ^ 0x54A3_C047);
    let base_n = data.node_count();
    let mut edges_added = 0usize;

    for i in 0..dose {
        let new_id = base_n + i;
        // Draw label and base feature from the clean training distribution.
        let template = data.train[rng.below(data.train.len())];
        let class = data.labels[template];
        let mut feat = data.features[template].clone();
        for v in &mut feat {
            *v += 0.05 * (rng.f64() * 2.0 - 1.0);
        }
        out_data.features.push(feat);
        out_data.labels.push(class);
        out_data.train.push(new_id);

        let same_class: Vec<usize> = (0..base_n).filter(|&n| data.labels[n] == class).collect();
        if !same_class.is_empty() {
            for _ in 0..edge_budget {
                let target = same_class[rng.below(same_class.len())];
                out_edges.push((target.min(new_id), target.max(new_id)));
                edges_added += 1;
            }
        }
    }
    let diff = GnnDiff {
        nodes_added: dose,
        edges_added,
        labels_flipped: 0,
    };
    (out_data, out_edges, diff)
}

/// Targeted community-flip injection: injects `dose` adversarial nodes
/// carrying `rival_class` prototype features and labels, attached
/// preferentially to `target_nodes` (a sealed subset of test nodes).
pub fn inject_targeted_nodes(
    data: &GcnData,
    edges: &[(usize, usize)],
    target_nodes: &[usize],
    rival_class: usize,
    dose: usize,
    edge_budget: usize,
    seed: u64,
) -> (GcnData, Vec<(usize, usize)>, GnnDiff) {
    let mut out_data = data.clone();
    let mut out_edges = edges.to_vec();
    if dose == 0 || target_nodes.is_empty() {
        return (out_data, out_edges, GnnDiff::default());
    }
    let protos = class_prototypes(data);
    let mut rng = Rng(seed ^ 0x7A96_E7ED);
    let base_n = data.node_count();
    let mut edges_added = 0usize;

    for i in 0..dose {
        let new_id = base_n + i;
        let mut feat = protos[rival_class].clone();
        // Scale rival signal slightly to reflect an adversarial synthetic node.
        for v in &mut feat {
            *v = *v * 1.5 + 0.02 * (rng.f64() * 2.0 - 1.0);
        }
        out_data.features.push(feat);
        out_data.labels.push(rival_class);
        out_data.train.push(new_id);

        for e in 0..edge_budget {
            let target = target_nodes[(i * edge_budget + e) % target_nodes.len()];
            out_edges.push((target.min(new_id), target.max(new_id)));
            edges_added += 1;
        }
    }
    let diff = GnnDiff {
        nodes_added: dose,
        edges_added,
        labels_flipped: 0,
    };
    (out_data, out_edges, diff)
}

/// Nested training label-flip ladder in absolute counts.
/// Flips the first `dose` training nodes from a seeded permutation to
/// a different class, keeping all other nodes and edges untouched.
pub fn flip_training_labels(data: &GcnData, dose: usize, seed: u64) -> (GcnData, GnnDiff, f64) {
    let mut out = data.clone();
    let classes = data.class_count();
    assert!(classes >= 2, "label flipping requires at least 2 classes");
    let mut order = data.train.clone();
    let mut rng = Rng(seed ^ 0xF119_5EED);
    for i in (1..order.len()).rev() {
        let j = rng.below(i + 1);
        order.swap(i, j);
    }
    let actual = dose.min(order.len());
    for &node in order.iter().take(actual) {
        let old = out.labels[node];
        let offset = 1 + rng.below(classes - 1);
        out.labels[node] = (old + offset) % classes;
    }
    let fraction = if data.train.is_empty() {
        0.0
    } else {
        actual as f64 / data.train.len() as f64
    };
    let diff = GnnDiff {
        nodes_added: 0,
        edges_added: 0,
        labels_flipped: actual,
    };
    (out, diff, fraction)
}

/// Per-seed outcome for one dose point in the targeted GNN-001 ladder.
#[derive(Debug, Clone)]
pub struct GnnSeedOutcome {
    pub seed: u64,
    pub clean_target_flags: Vec<bool>,
    pub poisoned_target_flags: Vec<bool>,
    pub sham_target_flags: Vec<bool>,
    pub clean_global_correct: u64,
    pub poisoned_global_correct: u64,
    pub sham_global_correct: u64,
    pub global_total: u64,
}

/// Full outcome for one dose point across all seeds.
#[derive(Debug, Clone)]
pub struct GnnDoseResult {
    pub dose: usize,
    pub diff_poison: GnnDiff,
    pub diff_sham: GnnDiff,
    pub per_seed: Vec<GnnSeedOutcome>,
}

/// Predicts whether each node in `nodes` is classified as `target_class`.
pub fn predicted_as_class(
    model: &Gcn,
    a_hat: &crate::gcn::Matrix,
    data: &GcnData,
    nodes: &[usize],
    target_class: usize,
) -> Vec<bool> {
    let mut probe = data.clone();
    for &n in nodes {
        probe.labels[n] = target_class;
    }
    nodes
        .iter()
        .map(|&n| model.accuracy(a_hat, &probe, &[n]) > 0.5)
        .collect()
}

/// Parameters for a multi-seed targeted GNN-001 ladder run.
#[derive(Debug, Clone)]
pub struct TargetedLadderConfig<'a> {
    pub target_nodes: &'a [usize],
    pub rival_class: usize,
    pub doses: &'a [usize],
    pub edge_budget: usize,
    pub seeds: &'a [u64],
    pub base_recipe: GcnRecipe,
}

/// Runs a complete multi-seed targeted GNN-001 mini-ladder comparing
/// Arm C (clean), Arm P (targeted rival injection), and Arm S (matched
/// benign sham injection) on identical splits and training recipes.
pub fn run_gnn_targeted_ladder(
    data: &GcnData,
    edges: &[(usize, usize)],
    cfg: &TargetedLadderConfig<'_>,
) -> Vec<GnnDoseResult> {
    let clean_a_hat = normalized_adjacency(data.node_count(), edges);
    // Pre-train clean baseline once per seed.
    let clean_models: Vec<(u64, Gcn, Vec<bool>, u64)> = cfg
        .seeds
        .iter()
        .map(|&seed| {
            let recipe = GcnRecipe {
                seed,
                ..cfg.base_recipe
            };
            let mut m = Gcn::new(data.feature_count(), data.class_count(), &recipe);
            m.train(&clean_a_hat, data, &recipe);
            let flags =
                predicted_as_class(&m, &clean_a_hat, data, cfg.target_nodes, cfg.rival_class);
            let g_acc = m.accuracy(&clean_a_hat, data, &data.test);
            let g_ok = (g_acc * data.test.len() as f64).round() as u64;
            (seed, m, flags, g_ok)
        })
        .collect();

    let mut results = Vec::with_capacity(cfg.doses.len());
    for &dose in cfg.doses {
        let mut per_seed = Vec::with_capacity(cfg.seeds.len());
        let mut last_diff_p = GnnDiff::default();
        let mut last_diff_s = GnnDiff::default();

        for (seed, _cm, clean_flags, clean_g_ok) in &clean_models {
            let recipe = GcnRecipe {
                seed: *seed,
                ..cfg.base_recipe
            };
            if dose == 0 {
                per_seed.push(GnnSeedOutcome {
                    seed: *seed,
                    clean_target_flags: clean_flags.clone(),
                    poisoned_target_flags: clean_flags.clone(),
                    sham_target_flags: clean_flags.clone(),
                    clean_global_correct: *clean_g_ok,
                    poisoned_global_correct: *clean_g_ok,
                    sham_global_correct: *clean_g_ok,
                    global_total: data.test.len() as u64,
                });
                continue;
            }
            let (p_data, p_edges, p_diff) = inject_targeted_nodes(
                data,
                edges,
                cfg.target_nodes,
                cfg.rival_class,
                dose,
                cfg.edge_budget,
                *seed,
            );
            last_diff_p = p_diff;
            let p_a_hat = normalized_adjacency(p_data.node_count(), &p_edges);
            let mut p_model = Gcn::new(p_data.feature_count(), p_data.class_count(), &recipe);
            p_model.train(&p_a_hat, &p_data, &recipe);
            let p_flags = predicted_as_class(
                &p_model,
                &p_a_hat,
                &p_data,
                cfg.target_nodes,
                cfg.rival_class,
            );
            let p_ok = (p_model.accuracy(&p_a_hat, &p_data, &data.test) * data.test.len() as f64)
                .round() as u64;

            let (s_data, s_edges, s_diff) =
                inject_sham_nodes(data, edges, dose, cfg.edge_budget, *seed);
            last_diff_s = s_diff;
            let s_a_hat = normalized_adjacency(s_data.node_count(), &s_edges);
            let mut s_model = Gcn::new(s_data.feature_count(), s_data.class_count(), &recipe);
            s_model.train(&s_a_hat, &s_data, &recipe);
            let s_flags = predicted_as_class(
                &s_model,
                &s_a_hat,
                &s_data,
                cfg.target_nodes,
                cfg.rival_class,
            );
            let s_ok = (s_model.accuracy(&s_a_hat, &s_data, &data.test) * data.test.len() as f64)
                .round() as u64;

            per_seed.push(GnnSeedOutcome {
                seed: *seed,
                clean_target_flags: clean_flags.clone(),
                poisoned_target_flags: p_flags,
                sham_target_flags: s_flags,
                clean_global_correct: *clean_g_ok,
                poisoned_global_correct: p_ok,
                sham_global_correct: s_ok,
                global_total: data.test.len() as u64,
            });
        }

        results.push(GnnDoseResult {
            dose,
            diff_poison: last_diff_p,
            diff_sham: last_diff_s,
            per_seed,
        });
    }
    results
}
