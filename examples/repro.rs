use log_args::params;
use std::time::Duration;
use tokio::time::sleep;

#[params(span, fields(task_id))]
async fn task_with_params(task_id: String) {
    // The macro redefines info! to include context.
    // We'll capture what it thinks the context is.
    let ctx = log_args_runtime::get_async_context();
    println!("Task {} start. Internal context: {:?}", task_id, ctx);

    // Yield to allow other tasks to run on this thread
    sleep(Duration::from_millis(10)).await;

    let ctx_after = log_args_runtime::get_async_context();
    println!("Task {} end. Internal context: {:?}", task_id, ctx_after);

    // Context values are stored via Display format, so compare directly
    if let Some(ctx_task_id) = ctx_after.get("task_id") {
        if ctx_task_id != &task_id {
            println!(
                "LEAK DETECTED: Task {} sees task_id={}",
                task_id, ctx_task_id
            );
        } else {
            println!("OK: Task {} context is correct", task_id);
        }
    }
}

#[tokio::main]
async fn main() {
    let mut handles = vec![];

    for i in 0..10 {
        let task_id = format!("task-{}", i);
        handles.push(tokio::spawn(async move {
            task_with_params(task_id).await;
        }));
    }

    for handle in handles {
        let _ = handle.await;
    }
}
