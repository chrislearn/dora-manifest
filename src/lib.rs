#![allow(clippy::large_enum_variant)]
#![doc = include_str!("../README.md")]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::str::FromStr;

pub use serde_yaml::Value;

mod afs;
mod error;
pub use crate::afs::*;
pub use crate::error::Error;

/// Type alias for dependencies map: alias -> DependencyInfo
pub type DepsSet = BTreeMap<String, DependencyInfo>;

/// The top-level `dora.yaml` structure
///
/// This represents the main manifest file for Dora packages.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[serde(bound(
    serialize = "Metadata: Serialize",
    deserialize = "Metadata: Deserialize<'de>"
))]
pub struct Manifest<Metadata = Value> {
    /// List of nodes defined in this package
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nodes: Vec<Node<Metadata>>,

    /// Dependencies on other Dora packages
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dependencies: Option<DepsSet>,
}

impl<Metadata> Default for Manifest<Metadata> {
    fn default() -> Self {
        Self {
            nodes: Vec::new(),
            dependencies: None,
        }
    }
}

impl Manifest<Value> {
    /// Parse contents of a `dora.yaml` file already loaded as a byte slice.
    pub fn from_slice(yaml_content: &[u8]) -> Result<Self, Error> {
        Self::from_slice_with_metadata(yaml_content)
    }

    /// Parse contents from a `dora.yaml` file on disk.
    pub fn from_path(yaml_path: impl AsRef<Path>) -> Result<Self, Error> {
        Self::from_path_with_metadata(yaml_path)
    }
}

impl FromStr for Manifest<Value> {
    type Err = Error;

    /// Parse contents of a `dora.yaml` file loaded as a string
    ///
    /// Note: this is **not** a file name, but file's content. See `from_path`.
    fn from_str(yaml_content: &str) -> Result<Self, Self::Err> {
        Self::from_slice_with_metadata(yaml_content.as_bytes())
    }
}

impl<Metadata: for<'a> Deserialize<'a>> Manifest<Metadata> {
    /// Parse `dora.yaml`, and parse its metadata into a custom Serde-compatible type.
    pub fn from_slice_with_metadata(yaml_content: &[u8]) -> Result<Self, Error> {
        let content = std::str::from_utf8(yaml_content)?;
        let manifest: Self = serde_yaml::from_str(content)?;
        Ok(manifest)
    }

    /// Parse contents from `dora.yaml` file on disk, with custom Serde-compatible metadata type.
    pub fn from_path_with_metadata(yaml_path: impl AsRef<Path>) -> Result<Self, Error> {
        let yaml_content = fs::read(yaml_path.as_ref())?;
        Self::from_slice_with_metadata(&yaml_content)
    }

    /// Get all exported nodes from this manifest
    pub fn exported_nodes(&self) -> impl Iterator<Item = &Node<Metadata>> {
        self.nodes.iter().filter(|n| n.export.unwrap_or(false))
    }

    /// Get a node by name
    pub fn get_node(&self, name: &str) -> Option<&Node<Metadata>> {
        self.nodes.iter().find(|n| n.name == name)
    }

    /// Get a mutable reference to a node by name
    pub fn get_node_mut(&mut self, name: &str) -> Option<&mut Node<Metadata>> {
        self.nodes.iter_mut().find(|n| n.name == name)
    }
}

/// A node definition in the Dora manifest
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[serde(bound(
    serialize = "Metadata: Serialize",
    deserialize = "Metadata: Deserialize<'de>"
))]
pub struct Node<Metadata = Value> {
    /// The name of the node (required)
    pub name: String,

    /// The programming language used (e.g., "python", "rust")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,

    /// Whether this node is exported for use by other packages
    #[serde(skip_serializing_if = "Option::is_none")]
    pub export: Option<bool>,

    /// Entry point file path (e.g., "./log1.py", "./dataflow.yaml")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry: Option<String>,

    /// Build command (e.g., "pip install numpy pyarrow")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub build: Option<String>,

    /// Input definitions for this node
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inputs: Vec<InputDef>,

    /// Output definitions for this node
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outputs: Vec<OutputDef>,

    /// Custom metadata for this node
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

impl<Metadata> Node<Metadata> {
    /// Create a new node with the given name
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            lang: None,
            export: None,
            entry: None,
            build: None,
            inputs: Vec::new(),
            outputs: Vec::new(),
            metadata: None,
        }
    }

    /// Check if this node is exported
    pub fn is_exported(&self) -> bool {
        self.export.unwrap_or(false)
    }

    /// Check if this node is a subflow (entry points to a .yaml file)
    pub fn is_subflow(&self) -> bool {
        self.entry
            .as_ref()
            .map(|e| e.ends_with(".yaml") || e.ends_with(".yml"))
            .unwrap_or(false)
    }
}

/// An input definition for a node
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct InputDef {
    /// The name of the input
    pub name: String,

    /// The data type of the input (e.g., "number", "string", "bytes")
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub data_type: Option<String>,

    /// Whether this input is required
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,

    /// Target mapping for subflows (e.g., "log_data/tick")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
}

impl InputDef {
    /// Create a new input definition with the given name
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            data_type: None,
            required: None,
            target: None,
        }
    }

    /// Check if this input is required
    pub fn is_required(&self) -> bool {
        self.required.unwrap_or(false)
    }
}

/// An output definition for a node
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct OutputDef {
    /// The name of the output
    pub name: String,

    /// The data type of the output (e.g., "number", "string", "bytes")
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub data_type: Option<String>,
}

impl OutputDef {
    /// Create a new output definition with the given name
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            data_type: None,
        }
    }
}

/// Dependency information for external Dora packages
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct DependencyInfo {
    /// The package name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub package: Option<String>,

    /// Path to the dependency (for local dependencies)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,

    /// Git repository URL
    #[serde(skip_serializing_if = "Option::is_none")]
    pub git: Option<String>,

    /// Git branch to use
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,

    /// Git tag to use
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,

    /// Git revision (commit hash) to use
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rev: Option<String>,

    /// List of nodes to import from the dependency
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nodes: Vec<String>,
}

impl DependencyInfo {
    /// Create a new dependency with a local path
    pub fn from_path(path: impl Into<String>) -> Self {
        Self {
            package: None,
            path: Some(path.into()),
            git: None,
            branch: None,
            tag: None,
            rev: None,
            nodes: Vec::new(),
        }
    }

    /// Create a new dependency from a git repository
    pub fn from_git(url: impl Into<String>) -> Self {
        Self {
            package: None,
            path: None,
            git: Some(url.into()),
            branch: None,
            tag: None,
            rev: None,
            nodes: Vec::new(),
        }
    }

    /// Check if this is a local path dependency
    pub fn is_local(&self) -> bool {
        self.path.is_some()
    }

    /// Check if this is a git dependency
    pub fn is_git(&self) -> bool {
        self.git.is_some()
    }
}

/// The dataflow graph definition (used in dataflow.yaml files)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub struct Dataflow {
    /// List of node instances in the graph
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub graph: Vec<GraphNode>,
}

impl Dataflow {
    /// Parse contents of a dataflow.yaml file already loaded as a byte slice.
    pub fn from_slice(yaml_content: &[u8]) -> Result<Self, Error> {
        let content = std::str::from_utf8(yaml_content)?;
        let dataflow: Self = serde_yaml::from_str(content)?;
        Ok(dataflow)
    }

    /// Parse contents from a dataflow.yaml file on disk.
    pub fn from_path(yaml_path: impl AsRef<Path>) -> Result<Self, Error> {
        let yaml_content = fs::read(yaml_path.as_ref())?;
        Self::from_slice(&yaml_content)
    }

    /// Get a graph node by id
    pub fn get_node(&self, id: &str) -> Option<&GraphNode> {
        self.graph.iter().find(|n| n.id == id)
    }

    /// Get a mutable reference to a graph node by id
    pub fn get_node_mut(&mut self, id: &str) -> Option<&mut GraphNode> {
        self.graph.iter_mut().find(|n| n.id == id)
    }
}

impl FromStr for Dataflow {
    type Err = Error;

    fn from_str(yaml_content: &str) -> Result<Self, Self::Err> {
        Self::from_slice(yaml_content.as_bytes())
    }
}

/// A node instance in the dataflow graph
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct GraphNode {
    /// Unique identifier for this node instance
    pub id: String,

    /// Reference to the node prototype (e.g., "sender", "out_log/log1")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proto: Option<String>,

    /// Input connections: input_name -> source (e.g., "send_data/data", "dora/timer/millis/10")
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub inputs: BTreeMap<String, String>,

    /// Environment variables for this node instance
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub env: BTreeMap<String, String>,
}

impl GraphNode {
    /// Create a new graph node with the given id
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            proto: None,
            inputs: BTreeMap::new(),
            env: BTreeMap::new(),
        }
    }

    /// Create a new graph node with an id and prototype
    pub fn with_proto(id: impl Into<String>, proto: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            proto: Some(proto.into()),
            inputs: BTreeMap::new(),
            env: BTreeMap::new(),
        }
    }

    /// Parse the prototype reference to get dependency alias and node name
    ///
    /// Returns (Some(alias), node_name) for "alias/node" format
    /// Returns (None, node_name) for plain "node" format
    pub fn parse_proto(&self) -> Option<(Option<&str>, &str)> {
        self.proto.as_ref().map(|p| {
            if let Some((alias, node)) = p.split_once('/') {
                (Some(alias), node)
            } else {
                (None, p.as_str())
            }
        })
    }

    /// Add an input connection
    pub fn add_input(&mut self, name: impl Into<String>, source: impl Into<String>) {
        self.inputs.insert(name.into(), source.into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn test_parse_manifest() {
        let manifest: Manifest = SAMPLE_MANIFEST.parse().unwrap();

        assert_eq!(manifest.nodes.len(), 2);

        let log1 = &manifest.nodes[0];
        assert_eq!(log1.name, "log1");
        assert_eq!(log1.lang, Some("python".to_string()));
        assert_eq!(log1.export, Some(true));
        assert!(log1.is_exported());
        assert_eq!(log1.entry, Some("./log1.py".to_string()));
        assert_eq!(log1.build, Some("pip install numpy pyarrow".to_string()));
        assert_eq!(log1.inputs.len(), 1);
        assert_eq!(log1.inputs[0].name, "tick");
        assert_eq!(log1.inputs[0].data_type, Some("number".to_string()));
        assert!(log1.inputs[0].is_required());

        let sender = &manifest.nodes[1];
        assert_eq!(sender.name, "sender");
        assert!(!sender.is_exported());

        let deps = manifest.dependencies.as_ref().unwrap();
        assert_eq!(deps.len(), 1);
        let out_log = deps.get("out_log").unwrap();
        assert_eq!(out_log.package, Some("log".to_string()));
        assert_eq!(out_log.path, Some("../metadata-log".to_string()));
        assert_eq!(out_log.nodes, vec!["log1", "log2"]);
    }

    #[test]
    fn test_parse_dataflow() {
        let dataflow: Dataflow = SAMPLE_DATAFLOW.parse().unwrap();

        assert_eq!(dataflow.graph.len(), 2);

        let send_data = &dataflow.graph[0];
        assert_eq!(send_data.id, "send_data");
        assert_eq!(send_data.proto, Some("sender".to_string()));
        assert_eq!(send_data.inputs.get("tick"), Some(&"dora/timer/millis/10".to_string()));

        // Test parse_proto
        let (alias, node) = send_data.parse_proto().unwrap();
        assert_eq!(alias, None);
        assert_eq!(node, "sender");

        let log_data = &dataflow.graph[1];
        assert_eq!(log_data.id, "log_data");
        let (alias, node) = log_data.parse_proto().unwrap();
        assert_eq!(alias, Some("out_log"));
        assert_eq!(node, "log1");
    }

    #[test]
    fn test_node_is_subflow() {
        let mut node = Node::<Value>::new("test");
        assert!(!node.is_subflow());

        node.entry = Some("./script.py".to_string());
        assert!(!node.is_subflow());

        node.entry = Some("./dataflow.yaml".to_string());
        assert!(node.is_subflow());

        node.entry = Some("./flow.yml".to_string());
        assert!(node.is_subflow());
    }

    #[test]
    fn test_exported_nodes() {
        let manifest: Manifest = SAMPLE_MANIFEST.parse().unwrap();
        let exported: Vec<_> = manifest.exported_nodes().collect();

        assert_eq!(exported.len(), 1);
        assert_eq!(exported[0].name, "log1");
    }

    #[test]
    fn test_get_node() {
        let manifest: Manifest = SAMPLE_MANIFEST.parse().unwrap();

        let log1 = manifest.get_node("log1").unwrap();
        assert_eq!(log1.name, "log1");

        assert!(manifest.get_node("nonexistent").is_none());
    }

    #[test]
    fn test_dependency_info() {
        let local_dep = DependencyInfo::from_path("../other-package");
        assert!(local_dep.is_local());
        assert!(!local_dep.is_git());

        let git_dep = DependencyInfo::from_git("https://github.com/user/repo.git");
        assert!(!git_dep.is_local());
        assert!(git_dep.is_git());
    }

    #[test]
    fn test_graph_node_builder() {
        let mut node = GraphNode::with_proto("my_node", "out_log/log1");
        node.add_input("tick", "sender/data");

        assert_eq!(node.id, "my_node");
        assert_eq!(node.proto, Some("out_log/log1".to_string()));
        assert_eq!(node.inputs.get("tick"), Some(&"sender/data".to_string()));
    }

    #[test]
    fn test_serialize_manifest() {
        let mut manifest = Manifest::<Value>::default();

        let mut node = Node::new("test_node");
        node.lang = Some("python".to_string());
        node.export = Some(true);
        node.entry = Some("./test.py".to_string());
        node.inputs.push(InputDef::new("input1"));
        node.outputs.push(OutputDef::new("output1"));
        manifest.nodes.push(node);

        let yaml = serde_yaml::to_string(&manifest).unwrap();

        // Parse it back
        let parsed: Manifest = yaml.parse().unwrap();
        assert_eq!(parsed.nodes.len(), 1);
        assert_eq!(parsed.nodes[0].name, "test_node");
    }
}
