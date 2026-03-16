use log_args::params;
use tracing::Level;

fn init_subscriber() {
    tracing_subscriber::fmt()
        .with_max_level(Level::DEBUG)
        .json()
        .flatten_event(true)
        .init();
}

// Only include selected parameters as fields; secret is excluded
#[params(span, fields(tenant_id, session_id))]
fn process_request(tenant_id: String, session_id: String, secret: String) {
    let _ = secret; // not logged
    info!("Processing request");
}

fn main() {
    init_subscriber();
    process_request(
        "acme-corp".into(),
        "client-123".into(),
        "should-not-log".into(),
    );
}
