use dora_manifest::{Dataflow, Manifest};

mod utils;

const SAMPLE_MANIFEST: &str = r#"
nodes:
  - name: log1
    lang: python
    export: true
    entry: ./log1.py
    build: pip install numpy pyarrow
    inputs:
      - name: tick
        type: number
        required: true
    outputs:
      - name: data
        type: number

  - name: sender
    lang: python
    export: false
    entry: ./send_data.py
    inputs:
      - name: tick
        type: number
        required: true
    outputs:
      - name: data
        type: number

dependencies:
  out_log:
    package: log
    path: ../metadata-log
    nodes: ["log1", "log2"]
"#;

const SAMPLE_DATAFLOW: &str = r#"
graph:
  - id: send_data
    proto: "sender"
    inputs:
      tick: dora/timer/millis/10

  - id: log_data
    proto: "out_log/log1"
    inputs:
      tick: send_data/data
"#;

#[test]
fn test_parse_manifest_from_str() {
    let manifest: Manifest = SAMPLE_MANIFEST.parse().unwrap();

    assert_eq!(manifest.nodes.len(), 2);

    // Test first node
    let log1 = &manifest.nodes[0];
    assert_eq!(log1.name, "log1");
    assert_eq!(log1.lang, Some("python".to_string()));
    assert_eq!(log1.export, Some(true));
    assert!(log1.is_exported());
    assert_eq!(log1.entry, Some("./log1.py".to_string()));
    assert_eq!(log1.build, Some("pip install numpy pyarrow".to_string()));

    // Test inputs
    assert_eq!(log1.inputs.len(), 1);
    assert_eq!(log1.inputs[0].name, "tick");
    assert_eq!(log1.inputs[0].data_type, Some("number".to_string()));
    assert!(log1.inputs[0].is_required());

    // Test outputs
    assert_eq!(log1.outputs.len(), 1);
    assert_eq!(log1.outputs[0].name, "data");
    assert_eq!(log1.outputs[0].data_type, Some("number".to_string()));

    // Test second node
    let sender = &manifest.nodes[1];
    assert_eq!(sender.name, "sender");
    assert!(!sender.is_exported());

    // Test dependencies
    let deps = manifest.dependencies.as_ref().unwrap();
    assert_eq!(deps.len(), 1);
    let out_log = deps.get("out_log").unwrap();
    assert_eq!(out_log.package, Some("log".to_string()));
    assert_eq!(out_log.path, Some("../metadata-log".to_string()));
    assert_eq!(out_log.nodes, vec!["log1", "log2"]);
}

#[test]
fn test_parse_manifest_from_slice() {
    let manifest = Manifest::from_slice(SAMPLE_MANIFEST.as_bytes()).unwrap();
    assert_eq!(manifest.nodes.len(), 2);
}

#[test]
fn test_parse_manifest_from_file() {
    let tempdir = utils::prepare(SAMPLE_MANIFEST, vec![]);
    let manifest = Manifest::from_path(tempdir.path().join("dora.yaml")).unwrap();
    assert_eq!(manifest.nodes.len(), 2);
}

#[test]
fn test_parse_dataflow_from_str() {
    let dataflow: Dataflow = SAMPLE_DATAFLOW.parse().unwrap();

    assert_eq!(dataflow.graph.len(), 2);

    // Test first node
    let send_data = &dataflow.graph[0];
    assert_eq!(send_data.id, "send_data");
    assert_eq!(send_data.proto, Some("sender".to_string()));
    assert_eq!(
        send_data.inputs.get("tick"),
        Some(&"dora/timer/millis/10".to_string())
    );

    // Test parse_proto for local reference
    let (alias, node) = send_data.parse_proto().unwrap();
    assert_eq!(alias, None);
    assert_eq!(node, "sender");

    // Test second node with dependency reference
    let log_data = &dataflow.graph[1];
    assert_eq!(log_data.id, "log_data");

    // Test parse_proto for dependency reference
    let (alias, node) = log_data.parse_proto().unwrap();
    assert_eq!(alias, Some("out_log"));
    assert_eq!(node, "log1");
}

#[test]
fn test_parse_empty_manifest() {
    let manifest: Manifest = "".parse().unwrap();
    assert!(manifest.nodes.is_empty());
    assert!(manifest.dependencies.is_none());
}

#[test]
fn test_parse_minimal_manifest() {
    let yaml = r#"
nodes:
  - name: simple_node
"#;
    let manifest: Manifest = yaml.parse().unwrap();
    assert_eq!(manifest.nodes.len(), 1);
    assert_eq!(manifest.nodes[0].name, "simple_node");
    assert!(manifest.nodes[0].lang.is_none());
    assert!(manifest.nodes[0].export.is_none());
    assert!(!manifest.nodes[0].is_exported());
}

#[test]
fn test_parse_git_dependency() {
    let yaml = r#"
nodes:
  - name: test_node

dependencies:
  remote_pkg:
    git: https://github.com/user/repo.git
    branch: main
    nodes: ["node1"]
"#;
    let manifest: Manifest = yaml.parse().unwrap();
    let deps = manifest.dependencies.as_ref().unwrap();
    let remote = deps.get("remote_pkg").unwrap();

    assert!(remote.is_git());
    assert!(!remote.is_local());
    assert_eq!(remote.git, Some("https://github.com/user/repo.git".to_string()));
    assert_eq!(remote.branch, Some("main".to_string()));
}

#[test]
fn test_parse_subflow_node() {
    let yaml = r#"
nodes:
  - name: flow_node
    export: true
    entry: ./dataflow.yaml
    inputs:
      - name: tick
        type: number
        required: true
        target: inner_node/tick
"#;
    let manifest: Manifest = yaml.parse().unwrap();
    let node = &manifest.nodes[0];

    assert!(node.is_subflow());
    assert_eq!(node.inputs[0].target, Some("inner_node/tick".to_string()));
}

#[test]
fn test_parse_dataflow_with_env() {
    let yaml = r#"
graph:
  - id: test_node
    proto: "my_node"
    inputs:
      data: source/output
    env:
      DEBUG: "true"
      LOG_LEVEL: info
"#;
    let dataflow: Dataflow = yaml.parse().unwrap();
    let node = &dataflow.graph[0];

    assert_eq!(node.env.get("DEBUG"), Some(&"true".to_string()));
    assert_eq!(node.env.get("LOG_LEVEL"), Some(&"info".to_string()));
}

#[test]
fn test_get_node_by_name() {
    let manifest: Manifest = SAMPLE_MANIFEST.parse().unwrap();

    let log1 = manifest.get_node("log1").unwrap();
    assert_eq!(log1.name, "log1");

    let sender = manifest.get_node("sender").unwrap();
    assert_eq!(sender.name, "sender");

    assert!(manifest.get_node("nonexistent").is_none());
}

#[test]
fn test_exported_nodes_iterator() {
    let manifest: Manifest = SAMPLE_MANIFEST.parse().unwrap();
    let exported: Vec<_> = manifest.exported_nodes().collect();

    assert_eq!(exported.len(), 1);
    assert_eq!(exported[0].name, "log1");
}

#[test]
fn test_dataflow_get_node() {
    let dataflow: Dataflow = SAMPLE_DATAFLOW.parse().unwrap();

    let send_data = dataflow.get_node("send_data").unwrap();
    assert_eq!(send_data.id, "send_data");

    assert!(dataflow.get_node("nonexistent").is_none());
}

#[test]
fn test_invalid_yaml() {
    let invalid = "nodes:\n  - name: [invalid";
    let result: Result<Manifest, _> = invalid.parse();
    assert!(result.is_err());
}
