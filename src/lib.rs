#![forbid(unsafe_code)]
//! BetterOffice diagramming and flowchart engine for SigmaOS.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Errors returned by diagram construction and export operations.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum DiagramError {
    #[error("node not found: {0}")]
    NodeNotFound(String),
    #[error("duplicate node id: {0}")]
    DuplicateNode(String),
    #[error("empty node id")]
    EmptyId,
}

/// Visual shape of a diagram node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeShape {
    Rectangle,
    Rounded,
    Diamond,
    Ellipse,
}

/// A single node on the diagram canvas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiagramNode {
    pub id: String,
    pub label: String,
    pub shape: NodeShape,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// A directed connector between two diagram nodes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagramEdge {
    pub from: String,
    pub to: String,
    pub label: Option<String>,
}

/// In-memory flowchart / architecture diagram with SVG and DOT export.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Diagram {
    pub title: String,
    pub nodes: Vec<DiagramNode>,
    pub edges: Vec<DiagramEdge>,
}

impl Diagram {
    /// Creates an empty diagram with the given title.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            nodes: Vec::new(),
            edges: Vec::new(),
        }
    }

    /// Adds a node, failing fast on empty or duplicate IDs.
    pub fn add_node(&mut self, node: DiagramNode) -> Result<(), DiagramError> {
        if node.id.trim().is_empty() {
            return Err(DiagramError::EmptyId);
        }
        if self.nodes.iter().any(|n| n.id == node.id) {
            return Err(DiagramError::DuplicateNode(node.id));
        }
        self.nodes.push(node);
        Ok(())
    }

    /// Connects two existing nodes with a directed edge.
    pub fn connect(
        &mut self,
        from: impl Into<String>,
        to: impl Into<String>,
        label: Option<String>,
    ) -> Result<(), DiagramError> {
        let from = from.into();
        let to = to.into();
        if !self.nodes.iter().any(|n| n.id == from) {
            return Err(DiagramError::NodeNotFound(from));
        }
        if !self.nodes.iter().any(|n| n.id == to) {
            return Err(DiagramError::NodeNotFound(to));
        }
        self.edges.push(DiagramEdge { from, to, label });
        Ok(())
    }

    /// Renders the diagram as a self-contained SVG document.
    pub fn to_svg(&self) -> String {
        let mut svg = String::from(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 960 600\">\n\
             <rect width=\"100%\" height=\"100%\" fill=\"#ffffff\"/>\n",
        );
        for edge in &self.edges {
            if let (Some(a), Some(b)) = (
                self.nodes.iter().find(|n| n.id == edge.from),
                self.nodes.iter().find(|n| n.id == edge.to),
            ) {
                let x1 = a.x + (a.width as i32) / 2;
                let y1 = a.y + (a.height as i32) / 2;
                let x2 = b.x + (b.width as i32) / 2;
                let y2 = b.y + (b.height as i32) / 2;
                svg.push_str(&format!(
                    "<line x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\" stroke=\"#475569\" stroke-width=\"2\"/>\n"
                ));
            }
        }
        for node in &self.nodes {
            let rx = if node.shape == NodeShape::Rounded {
                10
            } else {
                0
            };
            svg.push_str(&format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{rx}\" fill=\"#eff6ff\" stroke=\"#2563eb\" stroke-width=\"2\"/>\n",
                node.x, node.y, node.width, node.height
            ));
            let tx = node.x + (node.width as i32) / 2;
            let ty = node.y + (node.height as i32) / 2 + 5;
            svg.push_str(&format!(
                "<text x=\"{tx}\" y=\"{ty}\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"14\" fill=\"#0f172a\">{}</text>\n",
                escape_xml(&node.label)
            ));
        }
        svg.push_str("</svg>\n");
        svg
    }

    /// Exports the diagram in Graphviz DOT syntax.
    pub fn to_dot(&self) -> String {
        let mut dot = format!("digraph \"{}\" {{\n", escape_xml(&self.title));
        for node in &self.nodes {
            dot.push_str(&format!(
                "  \"{}\" [label=\"{}\"];\n",
                escape_xml(&node.id),
                escape_xml(&node.label)
            ));
        }
        for edge in &self.edges {
            match &edge.label {
                Some(lbl) => dot.push_str(&format!(
                    "  \"{}\" -> \"{}\" [label=\"{}\"];\n",
                    escape_xml(&edge.from),
                    escape_xml(&edge.to),
                    escape_xml(lbl)
                )),
                None => dot.push_str(&format!(
                    "  \"{}\" -> \"{}\";\n",
                    escape_xml(&edge.from),
                    escape_xml(&edge.to)
                )),
            }
        }
        dot.push_str("}\n");
        dot
    }
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_node(id: &str, x: i32, y: i32) -> DiagramNode {
        DiagramNode {
            id: id.to_string(),
            label: id.to_uppercase(),
            shape: NodeShape::Rounded,
            x,
            y,
            width: 140,
            height: 60,
        }
    }

    #[test]
    fn test_diagram_nodes_edges_and_svg_export_aaa() {
        // Arrange
        let mut d = Diagram::new("Flow");
        d.add_node(sample_node("start", 40, 40)).unwrap();
        d.add_node(sample_node("end", 280, 40)).unwrap();

        // Act
        d.connect("start", "end", Some("next".into())).unwrap();
        let svg = d.to_svg();
        let dot = d.to_dot();

        // Assert
        assert!(svg.contains("<svg"));
        assert!(svg.contains("START"));
        assert!(svg.contains("<line"));
        assert!(dot.contains("\"start\" -> \"end\" [label=\"next\"];"));
    }

    #[test]
    fn test_duplicate_node_and_missing_edge_fail_fast_aaa() {
        // Arrange
        let mut d = Diagram::new("Validation");
        d.add_node(sample_node("n1", 0, 0)).unwrap();

        // Act
        let dup = d.add_node(sample_node("n1", 10, 10));
        let missing = d.connect("n1", "ghost", None);

        // Assert
        assert_eq!(dup, Err(DiagramError::DuplicateNode("n1".into())));
        assert_eq!(missing, Err(DiagramError::NodeNotFound("ghost".into())));
    }
}
