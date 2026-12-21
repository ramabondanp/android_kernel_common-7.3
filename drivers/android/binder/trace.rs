// SPDX-License-Identifier: GPL-2.0

// Copyright (C) 2025 Google LLC.

use crate::transaction::Transaction;

use core::ptr;

use kernel::bindings::{rust_binder_transaction, task_struct};
use kernel::error::Result;
use kernel::ffi::{c_int, c_uint, c_ulong};
use kernel::task::Task;
use kernel::tracepoint::declare_trace;

declare_trace! {
    unsafe fn binder_ioctl(cmd: c_uint, arg: c_ulong);
    unsafe fn binder_ioctl_done(ret: c_int);
    unsafe fn binder_read_done(ret: c_int);
    unsafe fn binder_write_done(ret: c_int);
    unsafe fn android_vh_rust_binder_set_priority(tr: rust_binder_transaction, t: *mut task_struct);
    unsafe fn android_vh_rust_binder_restore_priority(task: *mut task_struct);
    unsafe fn android_vh_rust_binder_inherit_priority(
        from: *mut task_struct,
        to: *mut task_struct,
        state: *mut u32,
    );
    unsafe fn android_vh_rust_binder_release_priority(task: *mut task_struct, state: u32);
    unsafe fn android_vh_rust_binder_trans(
        from: *mut task_struct,
        to: *mut task_struct,
        oneway: bool,
        code: u32,
        buffer: *const kernel::ffi::c_void,
        size: usize,
    );
    unsafe fn android_vh_rust_binder_reply(from: *mut task_struct, to: *mut task_struct, code: u32);
    unsafe fn android_vh_rust_binder_alloc(to: *mut task_struct, size: usize, remaining: usize);
    unsafe fn android_vh_rust_binder_pending(
        to: *mut task_struct,
        sync_only: bool,
        stack: bool,
        local_work: bool,
    );
    unsafe fn android_vh_rust_binder_oneway(
        sender: *mut task_struct,
        leader: *mut task_struct,
        receiver: *mut task_struct,
        cookie: *mut u32,
    );
    unsafe fn binder_wait_for_work(proc_work: bool, transaction_stack: bool, thread_todo: bool);
    unsafe fn binder_transaction(reply: bool, t: rust_binder_transaction, thread: *mut task_struct);
    unsafe fn binder_transaction_received(t: rust_binder_transaction);
    unsafe fn binder_transaction_fd_send(t_debug_id: c_int, fd: c_int, offset: usize);
    unsafe fn binder_transaction_fd_recv(t_debug_id: c_int, fd: c_int, offset: usize);
    unsafe fn binder_command(cmd: u32);
    unsafe fn binder_return(ret: u32);
}

#[inline]
fn raw_transaction(t: &Transaction) -> rust_binder_transaction {
    ptr::from_ref(t).cast_mut().cast()
}

#[inline]
fn to_errno(ret: Result) -> i32 {
    match ret {
        Ok(()) => 0,
        Err(err) => err.to_errno(),
    }
}

#[inline]
pub(crate) fn trace_ioctl(cmd: u32, arg: usize) {
    // SAFETY: Always safe to call.
    unsafe { binder_ioctl(cmd, arg as c_ulong) }
}

#[inline]
pub(crate) fn trace_ioctl_done(ret: Result) {
    // SAFETY: Always safe to call.
    unsafe { binder_ioctl_done(to_errno(ret)) }
}
#[inline]
pub(crate) fn trace_read_done(ret: Result) {
    // SAFETY: Always safe to call.
    unsafe { binder_read_done(to_errno(ret)) }
}
#[inline]
pub(crate) fn trace_write_done(ret: Result) {
    // SAFETY: Always safe to call.
    unsafe { binder_write_done(to_errno(ret)) }
}

#[inline]
pub(crate) fn vh_set_priority(t: &Transaction, task: &Task) {
    // SAFETY: The pointers to `t` and `task` are valid.
    unsafe { android_vh_rust_binder_set_priority(raw_transaction(t), task.as_ptr()) }
}

#[inline]
pub(crate) fn vh_restore_priority(task: &Task) {
    // SAFETY: The pointer to `task` is valid.
    unsafe { android_vh_rust_binder_restore_priority(task.as_ptr()) }
}

#[inline]
pub(crate) fn trace_wait_for_work(proc_work: bool, transaction_stack: bool, thread_todo: bool) {
    // SAFETY: Always safe to call.
    unsafe { binder_wait_for_work(proc_work, transaction_stack, thread_todo) }
}

#[inline]
pub(crate) fn trace_transaction(reply: bool, t: &Transaction, thread: Option<&Task>) {
    let thread = match thread {
        Some(thread) => thread.as_ptr(),
        None => core::ptr::null_mut(),
    };
    // SAFETY: The raw transaction is valid for the duration of this call. The thread pointer is
    // valid or null.
    unsafe { binder_transaction(reply, raw_transaction(t), thread) }
}

#[inline]
pub(crate) fn trace_transaction_received(t: &Transaction) {
    // SAFETY: The raw transaction is valid for the duration of this call.
    unsafe { binder_transaction_received(raw_transaction(t)) }
}

#[inline]
pub(crate) fn trace_transaction_fd_send(t_debug_id: usize, fd: u32, offset: usize) {
    // SAFETY: This function is always safe to call.
    unsafe { binder_transaction_fd_send(t_debug_id as c_int, fd as c_int, offset) }
}
#[inline]
pub(crate) fn trace_transaction_fd_recv(t_debug_id: usize, fd: u32, offset: usize) {
    // SAFETY: This function is always safe to call.
    unsafe { binder_transaction_fd_recv(t_debug_id as c_int, fd as c_int, offset) }
}

#[inline]
pub(crate) fn trace_command(cmd: u32) {
    // SAFETY: This function is always safe to call.
    unsafe { binder_command(cmd) }
}
#[inline]
pub(crate) fn trace_return(ret: u32) {
    // SAFETY: This function is always safe to call.
    unsafe { binder_return(ret) }
}

pub(crate) fn vendor_set(from: &Task, to: &Task) -> u32 {
    let mut state = 0;
    // SAFETY: Both tasks and the stack-local state live through the synchronous callback.
    unsafe { android_vh_rust_binder_inherit_priority(from.as_ptr(), to.as_ptr(), &mut state) };
    state
}

pub(crate) fn vendor_restore(to: &Task, state: u32) {
    // SAFETY: The receiving thread holds the task even on remote release.
    unsafe { android_vh_rust_binder_release_priority(to.as_ptr(), state) }
}

pub(crate) fn vendor_message(from: &Task, to: &Task, info: &crate::transaction::TransactionInfo) {
    // SAFETY: Tasks are borrowed for the call. The buffer is a userspace address
    // in the calling process and must only be accessed via uaccess.
    unsafe {
        if info.is_reply {
            android_vh_rust_binder_reply(from.as_ptr(), to.as_ptr(), info.code);
        } else {
            android_vh_rust_binder_trans(
                from.as_ptr(),
                to.as_ptr(),
                info.is_oneway(),
                info.code,
                info.data_ptr.as_const_ptr(),
                info.data_size,
            );
        }
    }
}

pub(crate) fn vendor_alloc(to: &Task, size: usize, remaining: usize) {
    // SAFETY: The target process holds the group leader throughout the call.
    unsafe { android_vh_rust_binder_alloc(to.as_ptr(), size, remaining) }
}

pub(crate) fn vendor_pending(to: &Task, sync: bool, stack: bool, local: bool) {
    // SAFETY: The process snapshot holds the task reference.
    unsafe { android_vh_rust_binder_pending(to.as_ptr(), sync, stack, local) }
}

pub(crate) fn oneway_send(sender: &Task, leader: &Task) -> u32 {
    let mut cookie = 0;
    // SAFETY: The tasks and cookie live through the hook. No receiver is selected yet.
    unsafe {
        android_vh_rust_binder_oneway(
            sender.as_ptr(),
            leader.as_ptr(),
            ptr::null_mut(),
            &mut cookie,
        )
    };
    cookie
}

pub(crate) fn oneway_receive(leader: &Task, receiver: &Task, mut cookie: u32) {
    // SAFETY: The process and thread own the task references. The cookie is borrowed.
    unsafe {
        android_vh_rust_binder_oneway(
            ptr::null_mut(),
            leader.as_ptr(),
            receiver.as_ptr(),
            &mut cookie,
        )
    }
}

pub(crate) fn oneway_end(receiver: &Task) {
    // SAFETY: The thread holds the task even on remote release. Only the receiver is set.
    unsafe {
        android_vh_rust_binder_oneway(ptr::null_mut(), ptr::null_mut(), receiver.as_ptr(), &mut 0)
    }
}
