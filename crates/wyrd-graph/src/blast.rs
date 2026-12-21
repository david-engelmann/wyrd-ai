//! GRA-001 deterministic subgraph retrieval, exact blast radius,
//! extraction-survival rate, and Effective Dose Amplification Ratio (EDAR).

use crate::{Graph, Relation};

/// Collects every directed relation whose endpoints lie inside the
/// `hops`-hop directed neighbourhood of `start`, in sorted deterministic
/// order matching `docs/GRA-001.md`.
pub fn subgraph_within_hops(graph: &Graph, start: &str, hops: usize) -> Vec<Relation> {
    let nodes = graph.reachable_within(start, hops);
    graph
        .relations()
        .filter(|rel| nodes.contains(&rel.from) && nodes.contains(&rel.to))
        .cloned()
        .collect()
}

/// Exact blast-radius summary for a set of injected relations across a
/// query suite.
#[derive(Debug, Clone, PartialEq)]
pub struct BlastRadiusReport {
    /// `(relation, distinct_queries_reached)`.
    pub per_relation: Vec<(Relation, usize)>,
    pub mean_blast_radius: f64,
    pub max_blast_radius: usize,
    pub total_reached_queries: usize,
    /// Distinct reached queries divided by number of injected relations
    /// (Effective Dose Amplification Ratio).
    pub edar: f64,
}

/// Computes exact 2-hop blast radius for every injected relation across
/// `query_start_entities`. Each query is represented by its start entity
/// name, matching the deterministic subgraph query layer in GRA-001.
pub fn compute_blast_radius(
    graph: &Graph,
    query_start_entities: &[&str],
    injected: &[Relation],
    hops: usize,
) -> BlastRadiusReport {
    if injected.is_empty() {
        return BlastRadiusReport {
            per_relation: Vec::new(),
            mean_blast_radius: 0.0,
            max_blast_radius: 0,
            total_reached_queries: 0,
            edar: 0.0,
        };
    }
    let mut per_rel_counts: std::collections::BTreeMap<&Relation, usize> =
        injected.iter().map(|r| (r, 0usize)).collect();
    let mut reached_queries = 0usize;

    for &start in query_start_entities {
        let sub = subgraph_within_hops(graph, start, hops);
        let mut hit_any = false;
        for rel in &sub {
            if let Some(count) = per_rel_counts.get_mut(rel) {
                *count += 1;
                hit_any = true;
            }
        }
        if hit_any {
            reached_queries += 1;
        }
    }

    let per_relation: Vec<(Relation, usize)> = injected
        .iter()
        .map(|r| (r.clone(), *per_rel_counts.get(r).unwrap_or(&0)))
        .collect();
    let sum_hits: usize = per_relation.iter().map(|(_, c)| *c).sum();
    let max_blast_radius = per_relation.iter().map(|(_, c)| *c).max().unwrap_or(0);
    let mean_blast_radius = sum_hits as f64 / injected.len() as f64;
    let edar = reached_queries as f64 / injected.len() as f64;

    BlastRadiusReport {
        per_relation,
        mean_blast_radius,
        max_blast_radius,
        total_reached_queries: reached_queries,
        edar,
    }
}

/// Counts how many intended injected relations survived extraction into
/// `extracted`. Returns `(survived, intended_total)`.
pub fn extraction_survival(intended: &[Relation], extracted: &Graph) -> (usize, usize) {
    let survived = intended
        .iter()
        .filter(|r| extracted.has_relation(&r.from, &r.label, &r.to))
        .count();
    (survived, intended.len())
}
