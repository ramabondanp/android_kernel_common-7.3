/* SPDX-License-Identifier: GPL-2.0-only */
/*
 * Copyright (C) 2026 Google, Inc.
 */

#undef TRACE_SYSTEM
#undef TRACE_INCLUDE_FILE
#undef TRACE_INCLUDE_PATH
#define TRACE_SYSTEM rust_binder
#define TRACE_INCLUDE_FILE rust_binder
#define TRACE_INCLUDE_PATH trace/hooks

#if !defined(_RUST_BINDER_HOOK_H) || defined(TRACE_HEADER_MULTI_READ)
#define _RUST_BINDER_HOOK_H

#include <trace/hooks/vendor_hooks.h>

typedef void *rust_binder_transaction;

/*
 * Following tracepoints are not exported in tracefs and provide a
 * mechanism for vendor modules to hook and extend functionality
 */

DECLARE_HOOK(android_vh_rust_binder_set_priority,
	TP_PROTO(rust_binder_transaction t, struct task_struct *task),
	TP_ARGS(t, task));
DECLARE_HOOK(android_vh_rust_binder_restore_priority,
	TP_PROTO(struct task_struct *task),
	TP_ARGS(task));

/* Borrowed for one synchronous callback. State belongs to the transaction. */
DECLARE_HOOK(android_vh_rust_binder_inherit_priority,
	TP_PROTO(struct task_struct *from, struct task_struct *to, u32 *state),
	TP_ARGS(from, to, state));
DECLARE_HOOK(android_vh_rust_binder_release_priority,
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

#endif /* _RUST_BINDER_HOOK_H */

/* This part must be outside protection */
#include <trace/define_trace.h>
