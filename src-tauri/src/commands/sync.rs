use crate::worker_host::{self, EnqueueJobRequest};
use crate::export::zip::resolve_account_id_arg;

#[tauri::command]
pub async fn enqueue_job(req: EnqueueJobRequest) -> Result<String, String> {
    worker_host::enqueue_job_async(req).await
}

#[tauri::command]
pub async fn cancel_job(
    account_id: Option<String>,
    #[allow(non_snake_case)] accountId: Option<String>,
) -> Result<(), String> {
    let account_id = resolve_account_id_arg(account_id, accountId)?;
    worker_host::cancel_job_async(&account_id).await
}
