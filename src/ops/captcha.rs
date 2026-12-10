use crate::net::gate::Gate;
use crate::support::consts::{BASE_URL, TURNSTILE_ACTION, TURNSTILE_SITEKEY};
use crate::support::error::{QmsError, QmsResult};
use crate::support::log::lg;
use crate::support::shutdown;
use serde_json::json;

static SOLVER_LOCK: std::sync::OnceLock<tokio::sync::Mutex<()>> = std::sync::OnceLock::new();

fn solver_lock() -> &'static tokio::sync::Mutex<()> {
    SOLVER_LOCK.get_or_init(|| tokio::sync::Mutex::new(()))
}

pub async fn solve() -> QmsResult<String> {
    let _serial = solver_lock().lock().await;
    if shutdown::requested() {
        return Err(QmsError::Solver(String::from("stop was requested")));
    }
    let gate = Gate::open().await?;
    let submit = gate
        .call(
            "turnstile",
            json!({
                "url": format!("{}/", BASE_URL),
                "sitekey": TURNSTILE_SITEKEY,
                "action": TURNSTILE_ACTION,
            }),
        )
        .await?;
    let code = submit.get("status_code").and_then(|v| v.as_u64()).unwrap_or(0);
    if code != 202 {
        return Err(QmsError::Solver(String::from(
            "the solver refused the captcha task",
        )));
    }
    let task = submit
        .pointer("/body/task_id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| QmsError::Solver(String::from("the solver returned no task")))?
        .to_string();
    lg(&format!("Captcha task {} was accepted by the solver", task));
    let token = gate.wait(&task).await?;
    Ok(token)
}
