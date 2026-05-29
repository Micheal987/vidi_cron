use std::time::Duration;
use smol::{ Timer, future };
use chrono::Utc;
use crate::{
    cron::{ CronJobScheduler, CronTask },
    db::{ DatabaseCleanTask, EmailNotificationTask },
};

pub fn cron_init() {
    smol::spawn(async {
        // 1. 初始化任務實例
        let clean_job = DatabaseCleanTask { db_url: "postgres://localhost/prod".into() };
        let email_job = EmailNotificationTask { email: "admin@example.com".into() };

        // 2. 啟動前的「補做」檢查 (以清理任務為例)
        // 假設這個函數會去資料庫查 last_run_at
        check_and_run_catchup(&clean_job).await;

        // 3. 啟動長期運行的調度器
        // 任務 A: 每天凌晨 00:00 執行資料庫清理
        let scheduler1 = CronJobScheduler::new("0 0 0 * * * *", clean_job);
        scheduler1.start(future::pending());

        // 任務 B: 每小時執行一次郵件通知 (假設不需要補做)
        let (s, r) = smol::channel::bounded::<()>(1);
        let stop_signal = async move {
            let _ = r.recv().await;
        };
        let scheduler2 = CronJobScheduler::new("0 0 * * * * *", email_job);
        scheduler2.start(stop_signal);

        // 原本的 10 秒測試邏輯通常在生產環境會移除
        // 如果你想讓它運行一段時間自動關閉某個任務，可以保留：
        Timer::after(Duration::from_secs(10)).await;
        let _ = s.send(()).await;
        println!("背景任務：郵件通知任務已按計畫關閉，清理任務繼續運行。");
    }).detach();
}

/// 補做邏輯實現
async fn check_and_run_catchup(task: &DatabaseCleanTask) {
    println!("[啟動檢查] 正在確認上次執行紀錄...");

    // 這裡應從資料庫讀取上次執行日期
    // 偽代碼範例：
    // let last_run_date = db::get_last_run_date().await;
    let last_run_date = Utc::now().date_naive(); // 模擬已執行過
    let today = Utc::now().date_naive();

    if last_run_date < today {
        println!("[補做] 偵測到今日尚未執行，立即啟動補做...");
        // 這裡需要你的 CronTask Trait 支持手動觸發 run()
        task.run().await;
    } else {
        println!("[正常] 今日任務已執行過，跳過補做。");
    }
}
