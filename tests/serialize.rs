use dora_manifest::{Dataflow, DependencyInfo, GraphNode, InputDef, Manifest, Node, OutputDef, Value};

#[test]
fn test_serialize_basic_manifest() {
    let mut manifest: Manifest<Value> = Manifest::default();

    let mut node = Node::new("test_node");
    node.lang = Some("python".to_string());
    node.export = Some(true);
    node.entry = Some("./test.py".to_string());
    manifest.nodes.push(node);

    let yaml = serde_yaml::to_string(&manifest).unwrap();

    // Parse it back
    let parsed: Manifest = yaml.parse().unwrap();
    assert_eq!(parsed.nodes.len(), 1);
    assert_eq!(parsed.nodes[0].name, "test_node");
    assert_eq!(parsed.nodes[0].lang, Some("python".to_string()));
}

#[test]
fn test_serialize_node_with_inputs_outputs() {
    let mut manifest: Manifest<Value> = Manifest::default();

    let mut node = Node::new("processor");
    node.lang = Some("rust".to_string());

    let mut input = InputDef::new("data_in");
    input.data_type = Some("bytes".to_string());
    input.required = Some(true);
    node.inputs.push(input);

    let mut output = OutputDef::new("data_out");
    output.data_type = Some("bytes".to_string());
    node.outputs.push(output);

    manifest.nodes.push(node);

    let yaml = serde_yaml::to_string(&manifest).unwrap();
    let parsed: Manifest = yaml.parse().unwrap();

    assert_eq!(parsed.nodes[0].inputs.len(), 1);
    assert_eq!(parsed.nodes[0].inputs[0].name, "data_in");
    assert_eq!(parsed.nodes[0].outputs.len(), 1);
    assert_eq!(parsed.nodes[0].outputs[0].name, "data_out");
}

#[test]
fn test_serialize_manifest_with_dependencies() {
    let mut manifest: Manifest<Value> = Manifest::default();

    let node = Node::new("my_node");
    manifest.nodes.push(node);

    let mut deps = std::collections::BTreeMap::new();

    let mut local_dep = DependencyInfo::from_path("../other-package");
    local_dep.package = Some("other".to_string());
    local_dep.nodes = vec!["node1".to_string(), "node2".to_string()];
    deps.insert("other_pkg".to_string(), local_dep);

    let mut git_dep = DependencyInfo::from_git("https://github.com/user/repo.git");
    git_dep.branch = Some("main".to_string());
    git_dep.nodes = vec!["remote_node".to_string()];
    deps.insert("remote_pkg".to_string(), git_dep);

    manifest.dependencies = Some(deps);

    let yaml = serde_yaml::to_string(&manifest).unwrap();
    let parsed: Manifest = yaml.parse().unwrap();

    let deps = parsed.dependencies.as_ref().unwrap();
    assert_eq!(deps.len(), 2);

    let other = deps.get("other_pkg").unwrap();
    assert!(other.is_local());
    assert_eq!(other.path, Some("../other-package".to_string()));

    let remote = deps.get("remote_pkg").unwrap();
    assert!(remote.is_git());
    assert_eq!(remote.branch, Some("main".to_string()));
}

#[test]
fn test_serialize_dataflow() {
    let mut dataflow = Dataflow::default();

    let mut node1 = GraphNode::with_proto("sender", "my_sender");
    node1.add_input("tick", "dora/timer/millis/100");
    dataflow.graph.push(node1);

    let mut node2 = GraphNode::with_proto("processor", "pkg/processor_node");
    node2.add_input("data", "sender/output");
    node2.env.insert("DEBUG".to_string(), "true".to_string());
    dataflow.graph.push(node2);

    let yaml = serde_yaml::to_string(&dataflow).unwrap();
    let parsed: Dataflow = yaml.parse().unwrap();

    assert_eq!(parsed.graph.len(), 2);
    assert_eq!(parsed.graph[0].id, "sender");
    assert_eq!(parsed.graph[1].env.get("DEBUG"), Some(&"true".to_string()));
}

#[test]
fn test_roundtrip_complex_manifest() {
    let yaml = r#"
nodes:
  - name: data_source
    lang: python
    export: true
    entry: ./source.py
    build: pip install pandas
    inputs:
      - name: config
        type: string
        required: false
    outputs:
      - name: data
        type: bytes

  - name: processor
    lang: rust
    export: true
    entry: ./processor
    inputs:
      - name: data
        type: bytes
        required: true
    outputs:
      - name: result
        type: bytes

  - name: subflow
    export: true
    entry: ./inner.yaml
    inputs:
      - name: input
        type: number
        required: true
        target: inner_node/input

dependencies:
  utils:
    package: dora-utils
    path: ../utils
    nodes:
      - helper1
      - helper2
  remote:
    git: https://github.com/dora-rs/nodes.git
    tag: v1.0.0
    nodes:
      - remote_node
"#;

    let manifest: Manifest = yaml.parse().unwrap();
    let serialized = serde_yaml::to_string(&manifest).unwrap();
    let reparsed: Manifest = serialized.parse().unwrap();

    assert_eq!(manifest.nodes.len(), reparsed.nodes.len());
    assert_eq!(
        manifest.dependencies.as_ref().map(|d| d.len()),
        reparsed.dependencies.as_ref().map(|d| d.len())
    );
}

#[test]
fn test_serialize_empty_manifest() {
    let manifest: Manifest<Value> = Manifest::default();
    let yaml = serde_yaml::to_string(&manifest).unwrap();

    // Empty manifest should serialize to minimal YAML
    let parsed: Manifest = yaml.parse().unwrap();
    assert!(parsed.nodes.is_empty());
    assert!(parsed.dependencies.is_none());
}
