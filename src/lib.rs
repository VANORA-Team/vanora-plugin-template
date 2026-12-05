//! A starter Vanora plugin with a slash command and a model tool.

use vanora_plugin_sdk::serde_json::{Value, json};
use vanora_plugin_sdk::{
    CommandOutput, CommandSpec, EmptyConfig, Plugin, PluginError, PluginResult, Registrar,
    SessionCtx, ToolOutput, ToolSpec, export_plugin,
};

const HELLO_COMMAND: &str = "template-hello";
const ECHO_TOOL: &str = "template_echo";

#[derive(Default)]
pub struct StarterPlugin;

impl Plugin for StarterPlugin {
    type Config = EmptyConfig;

    fn register(&self, reg: &mut Registrar, _config: &Self::Config) -> PluginResult<()> {
        reg.command(
            CommandSpec::new(HELLO_COMMAND, "Ask the model to greet someone.")
                .argument_hint("[name]"),
        );
        reg.tool(
            ToolSpec::new(ECHO_TOOL, "Return the supplied text verbatim.").parameters(json!({
                "type": "object",
                "properties": { "text": { "type": "string" } },
                "required": ["text"]
            })),
        );
        Ok(())
    }

    fn execute_command(
        &self,
        name: &str,
        args: &str,
        _ctx: &SessionCtx,
    ) -> PluginResult<CommandOutput> {
        if name != HELLO_COMMAND {
            return Err(PluginError::unsupported(format!("unknown command: {name}")));
        }

        let prompt = match args.trim() {
            "" => "Greet the user briefly.".to_owned(),
            name => format!("Greet {name} briefly."),
        };
        Ok(CommandOutput::prompt(prompt))
    }

    fn execute_tool(
        &self,
        name: &str,
        input: Value,
        _ctx: &SessionCtx,
    ) -> PluginResult<ToolOutput> {
        if name != ECHO_TOOL {
            return Err(PluginError::unsupported(format!("unknown tool: {name}")));
        }

        let text = input["text"]
            .as_str()
            .ok_or_else(|| PluginError::invalid_params("text must be a string"))?;
        Ok(ToolOutput::text(text))
    }
}

export_plugin!(StarterPlugin);

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use vanora_plugin_sdk::ErrorCode;

    #[test]
    fn starter_command_registers_and_returns_a_prompt() {
        let runner = plugin_runner();
        let registrations = runner.activate_default().unwrap();
        assert_eq!(registrations.commands[0].name, HELLO_COMMAND);

        let ctx = SessionCtx::default();
        let output = runner
            .execute_command(HELLO_COMMAND, " Ada ", &ctx)
            .unwrap();
        assert_eq!(output.prompt.as_deref(), Some("Greet Ada briefly."));
        let output = runner.execute_command(HELLO_COMMAND, "", &ctx).unwrap();
        assert_eq!(output.prompt.as_deref(), Some("Greet the user briefly."));
    }

    #[test]
    fn echo_tool_registers_and_validates_input() {
        let runner = plugin_runner();
        let registrations = runner.activate_default().unwrap();
        assert_eq!(registrations.tools[0].name, ECHO_TOOL);

        let ctx = SessionCtx::default();
        let output = runner
            .execute_tool(ECHO_TOOL, json!({ "text": " hello " }), &ctx)
            .unwrap();
        assert_eq!(output.content, " hello ");
        let error = runner.execute_tool(ECHO_TOOL, json!({}), &ctx).unwrap_err();
        assert_eq!(error.code, ErrorCode::InvalidParams);
    }
}
