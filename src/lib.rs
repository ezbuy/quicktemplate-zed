use zed_extension_api::{self as zed, Result};

struct QTplExtension;

impl zed::Extension for QTplExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        _worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        Err("QTpl extension does not support language servers".into())
    }
}

zed::register_extension!(QTplExtension);