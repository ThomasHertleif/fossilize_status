use serde::{Deserialize, Serialize};
use tracing::instrument;

#[derive(Debug, Serialize, Deserialize)]
pub struct App {
    pub appid: u64,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Apps {
    pub apps: Vec<App>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AppList {
    pub applist: Apps,
}

impl AppList {
    #[instrument(skip(self))]
    pub fn find_app(&self, app_id: u64) -> Option<&App> {
        self.applist.apps.iter().find(|a| a.appid == app_id)
    }
}
