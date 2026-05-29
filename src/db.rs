use crate::cron::CronTask;
use async_trait::async_trait;
use chrono::Utc;
pub struct DatabaseCleanTask {
    pub db_url: String,
}

#[async_trait]
impl CronTask for DatabaseCleanTask {
    async fn run(&self) {
        println!("[{}] 正在清理資料庫: {}", Utc::now().format("%H:%M:%S"), self.db_url);
    }
}

pub struct EmailNotificationTask {
    pub email: String,
}

#[async_trait]
impl CronTask for EmailNotificationTask {
    async fn run(&self) {
        println!("[{}] 發送通知郵件至: {}", Utc::now().format("%H:%M:%S"), self.email);
    }
}
