//! Tool registry and execution

use super::Error;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Tool function signature
pub type ToolFn = Arc<dyn Fn(Value) -> Result<String, Error> + Send + Sync>;

/// Tool definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tool {
    /// Tool name
    pub name: String,

    /// Tool description
    pub description: String,

    /// JSON Schema for parameters
    pub parameters: serde_json::Value,
}

/// Tool registry
#[derive(Clone)]
pub struct ToolRegistry {
    tools: Arc<RwLock<HashMap<String, (Tool, ToolFn)>>>,
}

impl ToolRegistry {
    /// Create a new tool registry
    pub fn new() -> Self {
        ToolRegistry {
            tools: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register a tool
    pub async fn register(&self, tool: Tool, function: ToolFn) {
        let mut tools = self.tools.write().await;
        tools.insert(tool.name.clone(), (tool, function));
    }

    /// Get a tool by name
    pub async fn get(&self, name: &str) -> Option<Tool> {
        let tools = self.tools.read().await;
        tools.get(name).map(|(tool, _)| tool.clone())
    }

    /// List all tools
    pub async fn list(&self) -> Vec<Tool> {
        let tools = self.tools.read().await;
        tools.values().map(|(tool, _)| tool.clone()).collect()
    }

    /// Execute a tool
    pub async fn execute(&self, name: &str, arguments: &Value) -> Result<String, Error> {
        let tools = self.tools.read().await;
        let (_, function) = tools
            .get(name)
            .ok_or_else(|| Error::Tool(format!("Tool not found: {}", name)))?;

        function(arguments.clone())
    }

    /// Get tool schemas for LLM
    pub async fn schemas(&self) -> Vec<Value> {
        let tools = self.tools.read().await;
        tools
            .values()
            .map(|(tool, _)| {
                serde_json::json!({
                    "type": "function",
                    "function": {
                        "name": tool.name,
                        "description": tool.description,
                        "parameters": tool.parameters
                    }
                })
            })
            .collect()
    }
}

impl Default for ToolRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[tokio::test]
    async fn test_tool_registration() {
        let registry = ToolRegistry::new();

        let tool = Tool {
            name: "test_tool".to_string(),
            description: "A test tool".to_string(),
            parameters: json!({"type": "object"}),
        };

        let function: ToolFn = Arc::new(|_args| Ok("test result".to_string()));

        registry.register(tool, function).await;

        let retrieved = registry.get("test_tool").await;
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().name, "test_tool");
    }

    #[tokio::test]
    async fn test_tool_execution() {
        let registry = ToolRegistry::new();

        let tool = Tool {
            name: "echo".to_string(),
            description: "Echo back the input".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "message": {"type": "string"}
                }
            }),
        };

        let function: ToolFn = Arc::new(|args| {
            let message = args["message"]
                .as_str()
                .ok_or_else(|| Error::Tool("Invalid message".to_string()))?;
            Ok(message.to_string())
        });

        registry.register(tool, function).await;

        let result = registry
            .execute("echo", &json!({"message": "hello"}))
            .await
            .unwrap();

        assert_eq!(result, "hello");
    }
}
