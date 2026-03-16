use log_args::params;
use tracing::Level;

fn init_subscriber() {
    tracing_subscriber::fmt()
        .with_max_level(Level::DEBUG)
        .json()
        .flatten_event(true)
        .init();
}

struct Service {
    name: String,
}

impl Service {
    #[params(span, fields(op, self.name))]
    fn handle(&self, op: String) {
        info!("handling op");
    }
}

fn main() {
    init_subscriber();
    let svc = Service {
        name: "orders".into(),
    };
    svc.handle("create".into());
}
