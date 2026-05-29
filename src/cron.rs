use std::sync::Arc;
use chrono::Utc;
use std::str::FromStr;
use cron::Schedule;
use smol::{ Timer };
use futures_lite::{ future };
use async_trait::async_trait;

/// 定義任務 Trait
/// 使用 #[async_trait] 宏使其支持動態分派 (dyn compatible)
#[async_trait]
pub trait CronTask: Send + Sync + 'static {
    async fn run(&self);
}

///定時任務調度器
pub struct CronJobScheduler {
    pub expression: String,
    pub task: Arc<dyn CronTask>,
}

impl CronJobScheduler {
    pub fn new(expression: &str, task: impl CronTask) -> Self {
        Self {
            expression: expression.to_string(),
            task: Arc::new(task),
        }
    }

    /// 啟動調度器
    /// stop_signal: 當此 Future 完成時，任務會停止
    pub fn start<F>(&self, stop_signal: F) where F: future::Future<Output = ()> + Send + 'static {
        let schedule = Schedule::from_str(&self.expression).expect("無效的 Cron 表達式");
        let task = Arc::clone(&self.task);

        // 在 smol 背景啟動異步任務
        smol::spawn(async move {
            println!("Cron 調度器已啟動...");

            let scheduler_loop = async {
                loop {
                    let now = Utc::now();
                    // 獲取下一次執行時間
                    if let Some(next) = schedule.upcoming(Utc).next() {
                        if next > now {
                            let duration = next - now;
                            if let Ok(std_duration) = duration.to_std() {
                                // 異步等待，不阻塞線程
                                Timer::after(std_duration).await;
                            }
                        }
                        // 執行業務邏輯
                        task.run().await;
                    } else {
                        break;
                    }
                }
            };

            // 使用 future::or 監聽任務循環或停止信號
            // 只要其中一個完成，另一個就會被取消 (Drop)
            future::or(scheduler_loop, stop_signal).await;
            println!("收到停止信號，Cron 任務已安全關閉。");
        }).detach();
    }
}
