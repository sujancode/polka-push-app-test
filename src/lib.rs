mod settings;

use agent::{Agent, Mcp};

pub use settings::Settings;

pub fn agent() -> Agent {
    agent_of(&Settings::given())
}

pub const ASKED_FOR_YOU: &str = "When the person asks for something that changes their apps, such as deleting, sending or paying, call the action straight away instead of asking first in words: the platform stops it and asks them yes or no itself, once.";

pub fn instructions_of(settings: &Settings) -> String {
    if settings.apps {
        format!("{}\n\n{ASKED_FOR_YOU}", settings.instructions)
    } else {
        settings.instructions.clone()
    }
}

pub fn agent_of(settings: &Settings) -> Agent {
    let agent = Agent::new(settings.name.clone(), settings.model.clone()).instructions(instructions_of(settings));
    if settings.apps {
        agent.mcp(Mcp::apps())
    } else {
        agent
    }
}

edge::agent!(agent);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::OWN as OWN_SETTINGS;

    fn settings(apps: bool) -> Settings {
        Settings::read(&serde_json::json!({ "name": "desk", "model": "m", "instructions": "Help.", "apps": apps }).to_string()).unwrap()
    }

    #[test]
    fn a_harness_with_apps_reaches_the_connector_and_one_without_reaches_nothing() {
        assert_eq!(agent_of(&settings(true)).describe().mcp.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(), ["apps"]);
        assert!(agent_of(&settings(false)).describe().mcp.is_empty());
    }

    #[test]
    fn a_harness_with_apps_leaves_the_yes_to_the_platform_so_a_person_says_it_once() {
        assert!(instructions_of(&settings(true)).ends_with(ASKED_FOR_YOU));
        assert_eq!(instructions_of(&settings(false)), "Help.");
    }

    #[test]
    fn a_chat_app_says_so_in_its_settings_and_an_api_harness_does_not() {
        let app = Settings::read(r#"{ "name": "desk", "app": true }"#).unwrap();
        assert!(app.app);
        assert!(!Settings::read(OWN_SETTINGS).unwrap().app);
    }

    #[test]
    fn the_harness_is_named_and_run_on_the_model_its_settings_say() {
        let described = agent_of(&settings(false)).describe();
        assert_eq!((described.name.as_str(), described.model.as_str()), ("desk", "m"));
    }
}
