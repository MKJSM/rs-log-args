use log_args::params;
use tokio::task;
use tracing::Level;

fn init_subscriber() {
    tracing_subscriber::fmt()
        .with_max_level(Level::DEBUG)
        .json()
        .flatten_event(true)
        .init();
}

#[params(span, fields(tenant_id, session_id))]
async fn child(tenant_id: String, session_id: String) {
    debug!("child running");
}

#[params(span, fields(tenant_id, session_id))]
async fn parent(tenant_id: String, session_id: String) {
    info!("parent start");

    // Same-task propagation
    child(tenant_id.clone(), session_id.clone()).await;

    // Cross-task propagation: clone before moving into spawn
    let t = tenant_id.clone();
    let s = session_id.clone();
    let h = task::spawn(async move {
        child(t, s).await;
    });
    h.await.unwrap();

    info!("parent end");
}

#[tokio::main]
async fn main() {
    init_subscriber();
    parent("acme".into(), "sess-123".into()).await;
}
