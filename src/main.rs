use std::collections::BTreeMap;
use zellij_tile::prelude::*;

#[derive(Default)]
struct State {
    active_tab_position: usize,
    pane_manifest: PaneManifest,
}

register_plugin!(State);

impl State {
    fn get_panes_in_focused_tab(&self) -> Option<&Vec<PaneInfo>> {
        self.pane_manifest.panes.get(&self.active_tab_position)
    }

    fn focused_pane_id(&self) -> Result<(usize, PaneId), String> {
        let (tab_index, pane_id) = match get_focused_pane_info() {
            Ok(v) => v,
            Err(e) => {
                eprintln!("get_focused_pane_info failed: {}", e);
                return Err(e);
            }
        };
        Ok((tab_index, pane_id))
    }

    pub fn toggle_pane(&self, pane: &PaneInfo, pane_id: PaneId) -> Result<(), String> {
        if pane.is_suppressed {
            show_pane_with_id(pane_id, false, true);
        } else {
            hide_pane_with_id(pane_id);
        }
        Ok(())
    }
}

impl ZellijPlugin for State {
    fn load(&mut self, _configuration: BTreeMap<String, String>) {
        request_permission(&[
            PermissionType::ReadApplicationState,
            PermissionType::ChangeApplicationState,
            PermissionType::ReadCliPipes,
        ]);
        subscribe(&[EventType::TabUpdate, EventType::PaneUpdate]);
    }

    fn update(&mut self, event: Event) -> bool {
        match event {
            Event::TabUpdate(tabs) => {
                if let Some(focused) = get_focused_tab(&tabs) {
                    self.active_tab_position = focused.position;
                }
                false
            }
            Event::PaneUpdate(pane_manifest) => {
                self.pane_manifest = pane_manifest;
                false
            }
            _ => false,
        }
    }

    fn pipe(&mut self, pipe_message: PipeMessage) -> bool {
        match pipe_message.payload.as_deref() {
            Some(other) => {
                match self.get_panes_in_focused_tab() {
                    // Toggle panes in the focused tab matching the payload
                    Some(panes) => {
                        // Match against starts_with to be able to toggle pane groups by naming convention, 
                        // e.g. utility_0, utility_1 etc. can be toggled by utility_ as a group.
                        let matches: Vec<_> = panes.iter().filter(|p| p.title.starts_with(other)).collect();
                        if matches.is_empty() {
                            eprintln!("no panes matching '{}'", other);
                        }
                        for pane in matches {
                            let pane_id = PaneId::Terminal(pane.id);
                            if let Err(e) = self.toggle_pane(pane, pane_id) {
                                eprintln!("toggle_pane failed for pane {}: {}", pane.id, e);
                            }
                        }
                    }
                    None => eprintln!("no focused tab or no panes available"),
                }
            }
            // Hide focused pane. This is actually helpfull, but calling toggle_pane
            // is quiet cumbersome, as the focused pane can't be hidden - or does it?
            None => {
                match self.focused_pane_id() {
                    Ok((_, pane_id)) => {
                        if let Some(pane) = get_pane_info(pane_id) {
                            if let Err(e) = self.toggle_pane(&pane, pane_id) {
                                eprintln!("toggle_pane failed for focused pane {}: {}", pane.id, e);
                            }
                        } else {
                            eprintln!("get_pane_info returned None for focused pane");
                        }
                    }
                    Err(e) => eprintln!("focused_pane_id failed: {}", e),
                }
            }
        }

        false
    }
}
