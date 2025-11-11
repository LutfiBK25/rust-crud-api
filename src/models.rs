use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct Item {
    id: Uuid,
    name: String,
    description: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl Item {
    pub fn new(name: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            description: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn description(&self) -> String {
        self.description.clone().unwrap_or_default()
    }
}
#[derive(Debug, Deserialize)]

pub struct CreateItemPayload {
    pub name: String,
    pub description: Option<String>,
}
#[derive(Debug, Deserialize)]

pub struct UpdateItemPayload {
    pub name: Option<String>,
    pub description: Option<String>,
}
