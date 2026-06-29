//! Agent core orchestration

use super::{Config, Error, PromptBuilder, TaskExecutor, ToolRegistry};
use crate::{llm::LlmClient, memory::MemoryProvider, Result};
use serde_json::Value;

/// Main agent orchestrator
pub struct Agent {
    config: Config,
    llm_client: LlmClient,
    tool_registry: ToolRegistry,
    prompt_builder: PromptBuilder,
    executor: TaskExecutor,
    memory: Option<Box<dyn MemoryProvider>>,
}

impl Agent {
    /// Create a new agent
    pub fn new(
        config: Config,
        llm_client: LlmClient,
        tool_registry: ToolRegistry,
        memory: Option<Box<dyn MemoryProvider>>,
    ) -> Self {
        let prompt_builder = PromptBuilder::new(config.clone());
        let executor = TaskExecutor::new(config.clone(), tool_registry);

        Agent {
            config,
            llm_client,
            tool_registry,
            prompt_builder,
            executor,
            memory,
        }
    }

    /// Process a user message and return the response
    pub async fn process(&mut self, user_message: &str) -> Result<String, Error> {
        // Build prompt with context from memory and tools
        let prompt = self.prompt_builder.build(user_message).await
            .map_err(|e| Error::Prompt(e.to_string()))?;

        // Get LLM response
        let response = if self.config.streaming {
            self.llm_client.stream_chat(&prompt).await
                .map_err(|e| Error::Llm(e.to_string()))?
        } else {
            self.llm_client.chat(&prompt).await
                .map_err(|e| Error::Llm(e.to_string()))?
        };

        // Update memory if available
        if let Some(memory) = &mut self.memory {
            let _ = memory.store_turn(user_message, &response).await;
        }

        Ok(response)
    }

    /// Get the tool registry reference
    pub fn tools(&self) -> &ToolRegistry {
        &self.tool_registry
    }

    /// Get mutable reference to tool registry
    pub fn tools_mut(&mut self) -> &mut ToolRegistry {
        &mut self.tool_registry
    }
}
