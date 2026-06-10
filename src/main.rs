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
                self.pane_manifest = pane_manifest.clone();
                // eprintln!("All panes: {}", pane_manifest.encode_to_kdl());
                false
            }
            _ => false,
        }
    }

    fn pipe(&mut self, pipe_message: PipeMessage) -> bool {
        match pipe_message.payload.as_deref() {
            Some(other) => {
                if let Some(panes) = self.get_panes_in_focused_tab() {
                    for pane in panes.iter().filter(|pane| pane.title.starts_with(other)) {
                        let pane_id = PaneId::Terminal(pane.id);

                        if pane.is_suppressed {
                            show_pane_with_id(pane_id, false, true);
                        } else {
                            hide_pane_with_id(pane_id);
                        }
                    }
                }
            }
            None => {
                // TODO: implement focused pane toggle
            }
        }

        false
    }
}
