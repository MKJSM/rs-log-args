use std::cell::RefCell;
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

pub const WITH_CONTEXT_ENABLED: bool = cfg!(feature = "with_context");

thread_local! {
    static CONTEXT_STACK: RefCell<Vec<HashMap<String, String>>> = const { RefCell::new(Vec::new()) };
    static ASYNC_STACK_TL: RefCell<Vec<HashMap<String, String>>> = const { RefCell::new(Vec::new()) };
}

pub fn set_global_context(_: &str, _: &str) {}
pub fn get_global_context() -> Option<HashMap<String, String>> {
    None
}

pub fn get_context_merged() -> HashMap<String, String> {
    let mut ctx = ASYNC_STACK_TL.with(|s| {
        let b = s.borrow();
        b.iter().fold(HashMap::new(), |mut acc, c| {
            acc.extend(c.clone());
            acc
        })
    });
    ctx.extend(CONTEXT_STACK.with(|s| {
        let b = s.borrow();
        b.iter().fold(HashMap::new(), |mut acc, c| {
            acc.extend(c.clone());
            acc
        })
    }));
    ctx
}

pub fn get_context() -> HashMap<String, String> {
    get_context_merged()
}
pub fn get_async_context() -> HashMap<String, String> {
    get_context_merged()
}
pub fn get_context_all() -> HashMap<String, String> {
    get_context_merged()
}
pub fn get_context_value(key: &str) -> Option<String> {
    get_context_merged().get(key).cloned()
}
pub fn get_context_value_merged(key: &str) -> Option<String> {
    get_context_value(key)
}

pub struct ContextFut<F> {
    fut: F,
    stack: Vec<HashMap<String, String>>,
}

impl<F: Future> Future for ContextFut<F> {
    type Output = F::Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = unsafe { self.get_unchecked_mut() };
        let old_stack = ASYNC_STACK_TL.with(|s| {
            let old = s.borrow().clone();
            *s.borrow_mut() = this.stack.clone();
            old
        });
        let res = unsafe { Pin::new_unchecked(&mut this.fut) }.poll(cx);
        ASYNC_STACK_TL.with(|s| *s.borrow_mut() = old_stack);
        res
    }
}

pub async fn with_async_context<F, R>(new_context: HashMap<String, String>, fut: F) -> R
where
    F: Future<Output = R>,
{
    let mut stack = ASYNC_STACK_TL.with(|s| s.borrow().clone());
    stack.push(new_context);
    ContextFut { fut, stack }.await
}

pub fn scope_current_context<F: Future>(fut: F) -> impl Future<Output = F::Output> {
    let stack = ASYNC_STACK_TL.with(|s| s.borrow().clone());
    ContextFut { fut, stack }
}

pub fn instrument_spawn<F: Future>(fut: F) -> impl Future<Output = F::Output> {
    scope_current_context(::tracing::Instrument::instrument(
        fut,
        ::tracing::Span::current(),
    ))
}

#[macro_export]
macro_rules! log_with_context {
    ($log_macro:path, $context:expr, $($args:tt)*) => {
        {
            let ctx = $context;
            if !$crate::WITH_CONTEXT_ENABLED {
                $log_macro!($($args)*);
            } else {
                $log_macro!(context = ?ctx, $($args)*);
            }
        }
    };
}

#[macro_export]
macro_rules! info { ($($t:tt)*) => { $crate::log_with_context!(::tracing::info, $crate::get_context_merged(), $($t)*) }; }
#[macro_export]
macro_rules! warn { ($($t:tt)*) => { $crate::log_with_context!(::tracing::warn, $crate::get_context_merged(), $($t)*) }; }
#[macro_export]
macro_rules! error { ($($t:tt)*) => { $crate::log_with_context!(::tracing::error, $crate::get_context_merged(), $($t)*) }; }
#[macro_export]
macro_rules! debug { ($($t:tt)*) => { $crate::log_with_context!(::tracing::debug, $crate::get_context_merged(), $($t)*) }; }
#[macro_export]
macro_rules! trace { ($($t:tt)*) => { $crate::log_with_context!(::tracing::trace, $crate::get_context_merged(), $($t)*) }; }

pub struct ContextGuard;
impl Drop for ContextGuard {
    fn drop(&mut self) {
        CONTEXT_STACK.with(|s| {
            s.borrow_mut().pop();
        });
    }
}
pub fn push_context(c: HashMap<String, String>) -> ContextGuard {
    CONTEXT_STACK.with(|s| {
        s.borrow_mut().push(c);
    });
    ContextGuard
}
pub fn capture_context() -> ContextGuard {
    push_context(get_context_merged())
}

pub fn get_inherited_context_string() -> String {
    let ctx = get_context_merged();
    ctx.iter()
        .map(|(k, v)| format!("{}={}", k, v))
        .collect::<Vec<_>>()
        .join(",")
}

pub fn get_inherited_fields_map() -> HashMap<String, String> {
    get_context_merged()
}

#[doc(hidden)]
pub struct AsyncContextGuard;
impl Drop for AsyncContextGuard {
    fn drop(&mut self) {}
}
#[doc(hidden)]
pub fn push_async_context(_: HashMap<String, String>) -> AsyncContextGuard {
    AsyncContextGuard
}
#[doc(hidden)]
pub fn get_current_async_stack() -> Vec<HashMap<String, String>> {
    ASYNC_STACK_TL.with(|s| s.borrow().clone())
}
#[doc(hidden)]
pub fn get_current_task_context() -> HashMap<String, String> {
    get_context_merged()
}
#[doc(hidden)]
pub static TASK_CONTEXT_STACK: () = ();
#[doc(hidden)]
pub static TASK_CONTEXT_STACK_UNIT: () = ();
