/* SPDX-License-Identifier: GPL-2.0-only */
#undef TRACE_SYSTEM
#define TRACE_SYSTEM rust_binder
#undef TRACE_INCLUDE_PATH
#define TRACE_INCLUDE_PATH trace/hooks
#undef TRACE_INCLUDE_FILE
#define TRACE_INCLUDE_FILE rust_binder

#if !defined(_TRACE_HOOK_RUST_BINDER_H) || defined(TRACE_HEADER_MULTI_READ)
#define _TRACE_HOOK_RUST_BINDER_H
#include <trace/hooks/vendor_hooks.h>

struct task_struct;

/* All pointers are borrowed only for the duration of the callback. */
DECLARE_HOOK(android_vh_rust_binder_transaction_init,
	TP_PROTO(u32 *state), TP_ARGS(state));
/*
 * One-way transactions have no reply stack. On send, sender and leader
 * are set and a subscriber may mark the transaction via cookie. On
 * delivery, leader and receiver are set. On return to the pool or exit,
 * only receiver is set. The cookie is private to the kernel.
 */
DECLARE_HOOK(android_vh_rust_binder_oneway,
	TP_PROTO(struct task_struct *sender, struct task_struct *leader,
		 struct task_struct *receiver, u32 *cookie),
	TP_ARGS(sender, leader, receiver, cookie));
DECLARE_HOOK(android_vh_rust_binder_set_priority,
	TP_PROTO(struct task_struct *from, struct task_struct *to, u32 *state),
	TP_ARGS(from, to, state));
DECLARE_HOOK(android_vh_rust_binder_restore_priority,
	TP_PROTO(struct task_struct *task, u32 state), TP_ARGS(task, state));
DECLARE_HOOK(android_vh_rust_binder_trans,
	TP_PROTO(struct task_struct *from, struct task_struct *to, bool oneway,
		 u32 code, const void __user *buffer, size_t size),
	TP_ARGS(from, to, oneway, code, buffer, size));
DECLARE_HOOK(android_vh_rust_binder_reply,
	TP_PROTO(struct task_struct *from, struct task_struct *to, u32 code),
	TP_ARGS(from, to, code));
DECLARE_HOOK(android_vh_rust_binder_alloc,
	TP_PROTO(struct task_struct *to, size_t size, size_t remaining),
	TP_ARGS(to, size, remaining));
DECLARE_HOOK(android_vh_rust_binder_pending,
	TP_PROTO(struct task_struct *to, bool sync_only, bool stack, bool local_work),
	TP_ARGS(to, sync_only, stack, local_work));

/* Process context only. Snapshot callbacks run outside Binder locks. */
int rust_binder_scan_pending(u32 uid, bool sync_only);
#endif

#include <trace/define_trace.h>
