use std::collections::BTreeMap;
use zellij_tile::prelude::*;

#[derive(Default)]
struct State {
    tree_id: Option<PaneId>,
    debug_log: Vec<String>,
}

register_plugin!(State);

impl State {
    fn push_debug(&mut self, message: impl Into<String>) {
        self.debug_log.push(message.into());
        const MAX_DEBUG_LINES: usize = 50;
        if self.debug_log.len() > MAX_DEBUG_LINES {
            let overflow = self.debug_log.len() - MAX_DEBUG_LINES;
            self.debug_log.drain(0..overflow);
        }
    }

    fn focused_pane_id(&self) -> Result<PaneId, String> {
        let (_, pane_id) = get_focused_pane_info()?;
        Ok(pane_id)
    }

    fn pane_info(&self, pane_id: PaneId) -> Result<PaneInfo, String> {
        get_pane_info(pane_id).ok_or_else(|| "no pane info found".to_string())
    }

    fn tree_pane_id(&mut self) -> Result<PaneId, String> {
        if let Some(tree_id) = self.tree_id {
            return Ok(tree_id);
        }

        move_focus(Direction::Left);

        let tree_id = self.focused_pane_id()?;
        self.tree_id = Some(tree_id);

        Ok(tree_id)
    }
}

impl ZellijPlugin for State {
    fn load(&mut self, _configuration: BTreeMap<String, String>) {
        self.push_debug("load()");
        request_permission(&[
            PermissionType::ReadApplicationState,
            PermissionType::ChangeApplicationState,
            PermissionType::ReadCliPipes,
        ]);
        // subscribe(&[EventType::PaneRenderReport, EventType::Timer]);
    }

    fn pipe(&mut self, pipe_message: PipeMessage) -> bool {
        self.push_debug(format!(
            "pipe: source={:?} name={} payload={:?}",
            pipe_message.source, pipe_message.name, pipe_message.payload
        ));

        match pipe_message.payload.as_deref() {
            Some("tree") => {
                self.push_debug("tree: resolving tree pane id");
                let pane_id = match self.tree_pane_id() {
                    Ok(pane_id) => {
                        self.push_debug(format!("tree: pane_id={pane_id:?}"));
                        pane_id
                    }
                    Err(e) => {
                        self.push_debug(format!("tree_pane_id failed: {e}"));
                        return true;
                    }
                };

                self.push_debug("tree: loading pane info");
                let pane_info = match self.pane_info(pane_id) {
                    Ok(pane_info) => {
                        self.push_debug(format!(
                            "tree: pane_info loaded suppressed={} focused={} fullscreen={}",
                            pane_info.is_suppressed, pane_info.is_focused, pane_info.is_fullscreen
                        ));
                        pane_info
                    }
                    Err(e) => {
                        self.push_debug(format!("pane_info failed: {e}"));
                        return true;
                    }
                };

                if pane_info.is_suppressed {
                    self.push_debug("tree: calling show_pane_with_id");
                    show_pane_with_id(pane_id, false, true);
                } else {
                    self.push_debug("tree: calling hide_pane_with_id");
                    hide_pane_with_id(pane_id);
                }
            }
            Some("terminal") => {
                self.push_debug("terminal: not implemented");
            }
            Some("copilot") => {
                self.push_debug("copilot: not implemented");
            }
            Some(other) => {
                self.push_debug(format!("other payload: {other}"));
            }
            None => {
                self.push_debug("pipe payload: None");
            }
        }

        self.push_debug("pipe: done");
        true
    }

    fn render(&mut self, rows: usize, _cols: usize) {
        if self.debug_log.is_empty() {
            println!("no debug output");
            return;
        }

        let visible_rows = rows.max(1);
        let start = self.debug_log.len().saturating_sub(visible_rows);
        for line in self.debug_log.iter().skip(start) {
            println!("{line}");
        }
    }
}
