#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrayMenuEvent {
    ShowWindow,
    HideWindow,
    RunDiagnostics,
    SwitchRuntime { tool: String, version: String },
    Quit,
}

pub fn parse_tray_event_id(id: &str) -> Option<TrayMenuEvent> {
    match id {
        "show" => Some(TrayMenuEvent::ShowWindow),
        "hide" => Some(TrayMenuEvent::HideWindow),
        "doctor" => Some(TrayMenuEvent::RunDiagnostics),
        "quit" => Some(TrayMenuEvent::Quit),
        other if other.starts_with("switch:") => {
            let parts: Vec<&str> = other.trim_start_matches("switch:").split('@').collect();
            if parts.len() == 2 {
                Some(TrayMenuEvent::SwitchRuntime {
                    tool: parts[0].to_string(),
                    version: parts[1].to_string(),
                })
            } else {
                None
            }
        }
        _ => None,
    }
}

pub fn get_tray_title() -> &'static str {
    "DevIgnite - Runtime Manager"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_tray_events() {
        assert_eq!(parse_tray_event_id("show"), Some(TrayMenuEvent::ShowWindow));
        assert_eq!(
            parse_tray_event_id("doctor"),
            Some(TrayMenuEvent::RunDiagnostics)
        );
        assert_eq!(parse_tray_event_id("quit"), Some(TrayMenuEvent::Quit));
        assert_eq!(
            parse_tray_event_id("switch:node@20.11.0"),
            Some(TrayMenuEvent::SwitchRuntime {
                tool: "node".into(),
                version: "20.11.0".into(),
            })
        );
        assert_eq!(parse_tray_event_id("invalid"), None);
    }
}
