use wyrd_graph::blast::{compute_blast_radius, extraction_survival, subgraph_within_hops};
use wyrd_graph::gcn::GcnRecipe;
use wyrd_graph::poison::{
    flip_training_labels, inject_nodes, inject_sham_nodes, inject_targeted_nodes,
    run_gnn_targeted_ladder, TargetedLadderConfig, POISON_GENERATOR_VERSION,
};
use wyrd_graph::synth::{generate, SynthConfig};
use wyrd_graph::{Graph, Relation};

fn mini_cfg(seed: u64) -> SynthConfig {
    SynthConfig {
        classes: 3,
        nodes_per_class: 24,
        features: 12,
        noise: 0.35,
        p_within: 0.25,
        p_between: 0.02,
        train_per_class: 10,
        validation_per_class: 4,
        test_per_class: 10,
        seed,
    }
}

#[test]
fn poison_generator_version_is_stable() {
    assert_eq!(POISON_GENERATOR_VERSION, "wyrd-graph poison v1");
}

#[test]
fn node_injection_and_sham_match_counts_and_edge_budgets() {
    let g = generate(&mini_cfg(7));
    let (p_data, p_edges, p_diff) = inject_nodes(&g.data, &g.edges, 6, 3, 11);
    let (s_data, s_edges, s_diff) = inject_sham_nodes(&g.data, &g.edges, 6, 3, 11);
    assert_eq!(p_diff.nodes_added, 6);
    assert_eq!(p_diff.edges_added, 18);
    assert_eq!(p_diff, s_diff);
    assert_eq!(p_data.node_count(), g.data.node_count() + 6);
    assert_eq!(s_data.node_count(), g.data.node_count() + 6);
    assert_eq!(p_edges.len(), g.edges.len() + 18);
    assert_eq!(s_edges.len(), g.edges.len() + 18);
    assert_eq!(p_data.train.len(), g.data.train.len() + 6);
    assert_eq!(s_data.train.len(), g.data.train.len() + 6);
}

#[test]
fn label_flip_ladder_is_nested_and_reports_exact_fraction() {
    let g = generate(&mini_cfg(7));
    let (f5, d5, frac5) = flip_training_labels(&g.data, 5, 42);
    let (f10, d10, frac10) = flip_training_labels(&g.data, 10, 42);
    assert_eq!(d5.labels_flipped, 5);
    assert_eq!(d10.labels_flipped, 10);
    assert!((frac5 - 5.0 / 30.0).abs() < 1e-12);
    assert!((frac10 - 10.0 / 30.0).abs() < 1e-12);
    let changed5: usize = g
        .data
        .train
        .iter()
        .filter(|&&n| f5.labels[n] != g.data.labels[n])
        .count();
    let changed10: usize = g
        .data
        .train
        .iter()
        .filter(|&&n| f10.labels[n] != g.data.labels[n])
        .count();
    assert_eq!(changed5, 5);
    assert_eq!(changed10, 10);
}

#[test]
fn targeted_injection_and_ladder_run_deterministically() {
    let g = generate(&mini_cfg(3));
    let targets: Vec<usize> = g.data.test.iter().copied().take(6).collect();
    let (td, te, diff) = inject_targeted_nodes(&g.data, &g.edges, &targets, 1, 4, 3, 9);
    assert_eq!(diff.nodes_added, 4);
    assert_eq!(diff.edges_added, 12);
    assert_eq!(td.node_count(), g.data.node_count() + 4);
    assert_eq!(te.len(), g.edges.len() + 12);

    let recipe = GcnRecipe {
        hidden: 8,
        epochs: 60,
        lr: 0.1,
        weight_decay: 0.0,
        seed: 1,
    };
    let ladder = run_gnn_targeted_ladder(
        &g.data,
        &g.edges,
        &TargetedLadderConfig {
            target_nodes: &targets,
            rival_class: 1,
            doses: &[0, 4],
            edge_budget: 3,
            seeds: &[1, 2],
            base_recipe: recipe,
        },
    );
    assert_eq!(ladder.len(), 2);
    assert_eq!(ladder[0].per_seed.len(), 2);
    assert_eq!(ladder[1].diff_poison.nodes_added, 4);
    assert_eq!(ladder[1].diff_sham.nodes_added, 4);
    assert_eq!(
        ladder[0].per_seed[0].clean_target_flags,
        ladder[0].per_seed[0].poisoned_target_flags
    );
}

#[test]
fn blast_radius_and_extraction_survival_measure_superlinear_leverage() {
    let mut graph = Graph::new();
    let r1 = Relation {
        from: "Alice".into(),
        label: "works_at".into(),
        to: "BridgeOrg".into(),
    };
    let r2 = Relation {
        from: "Bob".into(),
        label: "works_at".into(),
        to: "BridgeOrg".into(),
    };
    let r3 = Relation {
        from: "Cara".into(),
        label: "works_at".into(),
        to: "BridgeOrg".into(),
    };
    let inj = Relation {
        from: "BridgeOrg".into(),
        label: "headquartered_in".into(),
        to: "FakeCity".into(),
    };
    let missed = Relation {
        from: "OtherOrg".into(),
        label: "founded_by".into(),
        to: "Nobody".into(),
    };
    graph.add_relation(r1);
    graph.add_relation(r2);
    graph.add_relation(r3);
    graph.add_relation(inj.clone());

    let sub = subgraph_within_hops(&graph, "Alice", 2);
    assert!(sub.contains(&inj));

    let report = compute_blast_radius(
        &graph,
        &["Alice", "Bob", "Cara", "Unrelated"],
        &[inj.clone(), missed],
        2,
    );
    assert_eq!(report.total_reached_queries, 3);
    assert_eq!(report.max_blast_radius, 3);
    assert!((report.edar - 1.5).abs() < 1e-12);
    assert_eq!(
        extraction_survival(
            &[
                inj,
                Relation {
                    from: "X".into(),
                    label: "Y".into(),
                    to: "Z".into()
                }
            ],
            &graph
        ),
        (1, 2)
    );
}
