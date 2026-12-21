// SPDX-License-Identifier: GPL-2.0-only
/* Synchronous C tracepoints for Rust Binder. */
#include <linux/sched.h>
#include <linux/export.h>
#define CREATE_TRACE_POINTS
#include <trace/hooks/rust_binder.h>

EXPORT_TRACEPOINT_SYMBOL_GPL(android_vh_rust_binder_transaction_init);
EXPORT_TRACEPOINT_SYMBOL_GPL(android_vh_rust_binder_oneway);
EXPORT_TRACEPOINT_SYMBOL_GPL(android_vh_rust_binder_set_priority);
EXPORT_TRACEPOINT_SYMBOL_GPL(android_vh_rust_binder_restore_priority);
EXPORT_TRACEPOINT_SYMBOL_GPL(android_vh_rust_binder_trans);
EXPORT_TRACEPOINT_SYMBOL_GPL(android_vh_rust_binder_reply);
EXPORT_TRACEPOINT_SYMBOL_GPL(android_vh_rust_binder_alloc);
EXPORT_TRACEPOINT_SYMBOL_GPL(android_vh_rust_binder_pending);
EXPORT_SYMBOL_GPL(rust_binder_scan_pending);

/* These entry points are internal to the composite Rust Binder driver. */
u32 rb_vendor_init(void);
u32 rb_vendor_oneway(struct task_struct *sender, struct task_struct *leader,
		     struct task_struct *receiver, u32 cookie);
u32 rb_vendor_set(struct task_struct *from, struct task_struct *to, u32 state);
void rb_vendor_restore(struct task_struct *to, u32 state);
void rb_vendor_trans(struct task_struct *from, struct task_struct *to, bool oneway,
		     u32 code, const void __user *buffer, size_t size);
void rb_vendor_reply(struct task_struct *from, struct task_struct *to, u32 code);
void rb_vendor_alloc(struct task_struct *to, size_t size, size_t remaining);
void rb_vendor_pending(struct task_struct *to, bool sync, bool stack, bool local);

u32 rb_vendor_oneway(struct task_struct *sender, struct task_struct *leader,
		     struct task_struct *receiver, u32 cookie)
{
	trace_android_vh_rust_binder_oneway(sender, leader, receiver, &cookie);
	return cookie;
}

u32 rb_vendor_init(void)
{
	u32 state = 0;

	trace_android_vh_rust_binder_transaction_init(&state);
	return state;
}

u32 rb_vendor_set(struct task_struct *from, struct task_struct *to, u32 state)
{
	trace_android_vh_rust_binder_set_priority(from, to, &state);
	return state;
}

void rb_vendor_restore(struct task_struct *to, u32 state)
{
	trace_android_vh_rust_binder_restore_priority(to, state);
}

void rb_vendor_trans(struct task_struct *from, struct task_struct *to, bool oneway,
		     u32 code, const void __user *buffer, size_t size)
{
	trace_android_vh_rust_binder_trans(from, to, oneway, code, buffer, size);
}

void rb_vendor_reply(struct task_struct *from, struct task_struct *to, u32 code)
{
	trace_android_vh_rust_binder_reply(from, to, code);
}

void rb_vendor_alloc(struct task_struct *to, size_t size, size_t remaining)
{
	trace_android_vh_rust_binder_alloc(to, size, remaining);
}

void rb_vendor_pending(struct task_struct *to, bool sync, bool stack, bool local)
{
	trace_android_vh_rust_binder_pending(to, sync, stack, local);
}
