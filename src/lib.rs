//! Job scheduler for recurring scrape tasks.
use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduledJob {
    pub id: String,
    pub name: String,
    pub cron_expr: String,
    pub payload: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub last_run: Option<DateTime<Utc>>,
    pub next_run: Option<DateTime<Utc>>,
    pub enabled: bool,
}

pub struct Scheduler { jobs: Arc<Mutex<HashMap<String, ScheduledJob>>> }

impl Scheduler {
    pub fn new() -> Self { Self { jobs: Arc::new(Mutex::new(HashMap::new())) } }

    pub fn add(&self, name: &str, cron: &str, payload: serde_json::Value) -> Result<String> {
        let id = Uuid::new_v4().to_string();
        let job = ScheduledJob { id: id.clone(), name: name.into(), cron_expr: cron.into(), payload, created_at: Utc::now(), last_run: None, next_run: None, enabled: true };
        self.jobs.lock().unwrap().insert(id.clone(), job);
        Ok(id)
    }

    pub fn remove(&self, id: &str) -> bool { self.jobs.lock().unwrap().remove(id).is_some() }

    pub fn list(&self) -> Vec<ScheduledJob> { self.jobs.lock().unwrap().values().cloned().collect() }

    pub fn enable(&self, id: &str) { if let Some(j) = self.jobs.lock().unwrap().get_mut(id) { j.enabled = true; } }
    pub fn disable(&self, id: &str) { if let Some(j) = self.jobs.lock().unwrap().get_mut(id) { j.enabled = false; } }
}
