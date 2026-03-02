use crate::rules::rule::{RuleSet, Rule};
use std::fs;
use std::path::Path;
use tokio::fs::File;
use tokio::io::AsyncReadExt;

pub struct RuleLoader {
    rules_file: String,
}

impl RuleLoader {
    pub fn new(rules_file: String) -> Self {
        Self { rules_file }
    }

    pub async fn load_rules(&self) -> crate::errors::Result<RuleSet> {
        let path = Path::new(&self.rules_file);
        
        if !path.exists() {
            return Err(crate::errors::FirewallError::NotFound(format!("Rules file not found: {}", self.rules_file)));
        }

        let mut file = File::open(&self.rules_file).await?;
        let mut contents = String::new();
        file.read_to_string(&mut contents).await?;

        // Try JSON format first
        if self.rules_file.ends_with(".json") {
            self.load_json_rules(&contents).await
        } else if self.rules_file.ends_with(".toml") {
            self.load_toml_rules(&contents).await
        } else {
            Err(crate::errors::FirewallError::Rule("Unsupported file format. Use .json or .toml".to_string()))
        }
    }

    async fn load_json_rules(&self, contents: &str) -> crate::errors::Result<RuleSet> {
        let rule_set: RuleSet = serde_json::from_str(contents)?;
        Ok(rule_set)
    }

    async fn load_toml_rules(&self, contents: &str) -> crate::errors::Result<RuleSet> {
        let rule_set: RuleSet = toml::from_str(contents)?;
        Ok(rule_set)
    }

    pub async fn save_rules(&self, rule_set: &RuleSet) -> crate::errors::Result<()> {
        let contents = if self.rules_file.ends_with(".json") {
            serde_json::to_string_pretty(rule_set)?
        } else if self.rules_file.ends_with(".toml") {
            toml::to_string_pretty(rule_set)?
        } else {
            return Err(crate::errors::FirewallError::Rule("Unsupported file format. Use .json or .toml".to_string()));
        };

        fs::write(&self.rules_file, contents)?;
        Ok(())
    }

    pub async fn reload_rules(&self) -> crate::errors::Result<RuleSet> {
        self.load_rules().await
    }

    pub fn validate_rules_file(&self) -> crate::errors::Result<Vec<String>> {
        let path = Path::new(&self.rules_file);
        let mut errors = Vec::new();

        // Check if file exists
        if !path.exists() {
            errors.push(format!("Rules file does not exist: {}", self.rules_file));
            return Ok(errors);
        }

        // Check file permissions
        match fs::metadata(&self.rules_file) {
            Ok(metadata) => {
                if metadata.permissions().readonly() {
                    errors.push("Rules file is not writable".to_string());
                }
            }
            Err(e) => {
                errors.push(format!("Cannot read rules file metadata: {}", e));
            }
        }

        // Try to parse the file
        match fs::read_to_string(&self.rules_file) {
            Ok(contents) => {
                if self.rules_file.ends_with(".json") {
                    match serde_json::from_str::<RuleSet>(&contents) {
                        Ok(_) => {}, // Valid JSON
                        Err(e) => errors.push(format!("Invalid JSON format: {}", e)),
                    }
                } else if self.rules_file.ends_with(".toml") {
                    match toml::from_str::<RuleSet>(&contents) {
                        Ok(_) => {}, // Valid TOML
                        Err(e) => errors.push(format!("Invalid TOML format: {}", e)),
                    }
                }
            }
            Err(e) => {
                errors.push(format!("Cannot read rules file: {}", e));
            }
        }

        Ok(errors)
    }

    pub async fn create_default_rules_file(&self) -> crate::errors::Result<()> {
        let default_rules = self.create_default_rule_set();
        self.save_rules(&default_rules).await
    }

    fn create_default_rule_set(&self) -> RuleSet {
        let mut rule_set = RuleSet::new();

        // Default allow established connections
        let allow_established = Rule::new(
            "allow_established".to_string(),
            "Allow Established Connections".to_string(),
            crate::rules::rule::RuleAction::Allow,
            100,
        ).with_condition(crate::rules::rule::RuleCondition {
            state: Some(crate::rules::rule::ConditionValue::Single("established".to_string())),
            ..Default::default()
        }).with_description("Allow established and related connections".to_string());

        // Default allow loopback
        let allow_loopback = Rule::new(
            "allow_loopback".to_string(),
            "Allow Loopback".to_string(),
            crate::rules::rule::RuleAction::Allow,
            90,
        ).with_condition(crate::rules::rule::RuleCondition {
            source_ip: Some(crate::rules::rule::ConditionValue::Single("127.0.0.1".to_string())),
            ..Default::default()
        }).with_description("Allow all loopback traffic".to_string());

        // Default deny all
        let deny_all = Rule::new(
            "deny_all".to_string(),
            "Deny All".to_string(),
            crate::rules::rule::RuleAction::Deny,
            1000,
        ).with_description("Deny all traffic by default".to_string());

        rule_set.add_rule(allow_established);
        rule_set.add_rule(allow_loopback);
        rule_set.add_rule(deny_all);

        rule_set
    }

    pub async fn backup_rules(&self, backup_path: &str) -> crate::errors::Result<()> {
        let rule_set = self.load_rules().await?;
        
        let backup_contents = serde_json::to_string_pretty(&rule_set)?;
        fs::write(backup_path, backup_contents)?;
        
        Ok(())
    }

    pub async fn restore_rules(&self, backup_path: &str) -> crate::errors::Result<()> {
        let backup_contents = fs::read_to_string(backup_path)?;
        let rule_set: RuleSet = serde_json::from_str(&backup_contents)?;
        
        self.save_rules(&rule_set).await
    }

    pub fn get_rules_file_path(&self) -> &str {
        &self.rules_file
    }

    pub async fn watch_rules_file<F>(&self, mut callback: F) -> crate::errors::Result<()>
    where
        F: FnMut(RuleSet) + Send + 'static,
    {
        use tokio::fs;
        use std::time::Duration;

        let mut last_modified = self.get_file_modified_time().await?;

        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;

            if let Ok(current_modified) = self.get_file_modified_time().await {
                if current_modified > last_modified {
                    match self.load_rules().await {
                        Ok(rule_set) => {
                            callback(rule_set);
                            last_modified = current_modified;
                        }
                        Err(e) => {
                            eprintln!("Error reloading rules: {}", e);
                        }
                    }
                }
            }
        }
    }

    async fn get_file_modified_time(&self) -> crate::errors::Result<std::time::SystemTime> {
        let metadata = fs::metadata(&self.rules_file).await?;
        Ok(metadata.modified()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[tokio::test]
    async fn test_load_json_rules() {
        let temp_file = NamedTempFile::new().unwrap();
        let rules_content = r#"
        {
            "rules": [
                {
                    "id": "test_rule",
                    "name": "Test Rule",
                    "action": "Allow",
                    "enabled": true,
                    "priority": 10,
                    "conditions": {
                        "source_port": 80
                    },
                    "description": "Test rule",
                    "created_at": "2024-01-01T00:00:00Z",
                    "hits": 0
                }
            ],
            "metadata": {
                "version": "1.0",
                "last_modified": "2024-01-01T00:00:00Z",
                "total_rules": 1
            }
        }
        "#;

        fs::write(temp_file.path(), rules_content).unwrap();
        
        let loader = RuleLoader::new(temp_file.path().to_string_lossy().to_string());
        let rule_set = loader.load_rules().await.unwrap();
        
        assert_eq!(rule_set.rules.len(), 1);
        assert_eq!(rule_set.rules[0].id, "test_rule");
    }

    #[tokio::test]
    async fn test_save_and_load_rules() {
        let temp_file = NamedTempFile::new().unwrap();
        let loader = RuleLoader::new(temp_file.path().to_string_lossy().to_string());
        
        let original_rule_set = loader.create_default_rule_set();
        loader.save_rules(&original_rule_set).await.unwrap();
        
        let loaded_rule_set = loader.load_rules().await.unwrap();
        
        assert_eq!(original_rule_set.rules.len(), loaded_rule_set.rules.len());
        assert_eq!(original_rule_set.metadata.version, loaded_rule_set.metadata.version);
    }
}
