use serde::Deserialize;

pub const OWN: &str = include_str!("../harness.json");
pub const MODEL: &str = "@cf/zai-org/glm-5.3";
const NAME: &str = "harness";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub instructions: String,
    #[serde(default)]
    pub apps: bool,
    #[serde(default)]
    pub app: bool,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub voice: bool,
}

impl Settings {
    pub fn read(text: &str) -> Result<Self, serde_json::Error> {
        let mut settings: Settings = serde_json::from_str(text)?;
        if settings.name.trim().is_empty() {
            settings.name = NAME.into();
        }
        if settings.model.trim().is_empty() {
            settings.model = MODEL.into();
        }
        Ok(settings)
    }

    pub fn title(&self) -> String {
        if self.title.trim().is_empty() {
            self.name.clone()
        } else {
            self.title.trim().to_string()
        }
    }

    pub fn given() -> Self {
        edge::settings()
            .and_then(|given| Self::read(&given).ok())
            .unwrap_or_else(|| Self::read(OWN).expect("harness.json is the starter's own settings"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calls_are_off_unless_the_settings_turn_them_on() {
        assert!(!Settings::read(r#"{ "name": "desk" }"#).unwrap().voice);
        assert!(Settings::read(r#"{ "name": "desk", "voice": true }"#).unwrap().voice);
    }

    #[test]
    fn an_app_is_titled_as_it_was_named_in_the_console_or_else_by_its_name() {
        assert_eq!(Settings::read(r#"{ "name": "mail-desk", "title": "Mail desk" }"#).unwrap().title(), "Mail desk");
        assert_eq!(Settings::read(r#"{ "name": "mail-desk" }"#).unwrap().title(), "mail-desk");
    }

    #[test]
    fn the_settings_kept_beside_the_code_are_read() {
        let own = Settings::read(OWN).unwrap();
        assert_eq!(own.name, "push-app-test");
        assert!(!own.instructions.is_empty());
    }

    #[test]
    fn a_name_or_model_left_out_falls_back_and_apps_are_off_unless_asked() {
        let settings = Settings::read(r#"{ "instructions": "Be brief." }"#).unwrap();
        assert_eq!((settings.name.as_str(), settings.model.as_str(), settings.apps), (NAME, MODEL, false));
    }

    #[test]
    fn settings_that_are_not_json_are_refused() {
        assert!(Settings::read("not json").is_err());
    }
}
