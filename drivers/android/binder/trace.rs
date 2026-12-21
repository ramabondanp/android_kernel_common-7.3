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

unsafe extern "C" {
    fn rb_vendor_init() -> u32;
    fn rb_vendor_oneway(
        sender: *mut kernel::ffi::c_void,
        leader: *mut kernel::ffi::c_void,
        receiver: *mut kernel::ffi::c_void,
        cookie: u32,
    ) -> u32;
    fn rb_vendor_set(from: *mut kernel::ffi::c_void, to: *mut kernel::ffi::c_void, state: u32) -> u32;
    fn rb_vendor_restore(to: *mut kernel::ffi::c_void, state: u32);
    fn rb_vendor_trans(from: *mut kernel::ffi::c_void, to: *mut kernel::ffi::c_void, oneway: bool,
                       code: u32, data: *const kernel::ffi::c_void, size: usize);
    fn rb_vendor_reply(from: *mut kernel::ffi::c_void, to: *mut kernel::ffi::c_void, code: u32);
    fn rb_vendor_alloc(to: *mut kernel::ffi::c_void, size: usize, remaining: usize);
    fn rb_vendor_pending(to: *mut kernel::ffi::c_void, sync: bool, stack: bool, local: bool);
}

pub(crate) fn oneway_send(sender: &Task, leader: &Task) -> u32 {
    // SAFETY: Both tasks are held during the callback. No receiver is selected yet.
    unsafe { rb_vendor_oneway(sender.as_ptr().cast(), leader.as_ptr().cast(), ptr::null_mut(), 0) }
}

pub(crate) fn oneway_receive(leader: &Task, receiver: &Task, cookie: u32) {
    // SAFETY: The process and thread own the two borrowed task references.
    unsafe {
        rb_vendor_oneway(
            ptr::null_mut(),
            leader.as_ptr().cast(),
            receiver.as_ptr().cast(),
            cookie,
        );
    }
}

pub(crate) fn oneway_end(receiver: &Task) {
    // SAFETY: The thread holds the task even on remote release.
    unsafe { rb_vendor_oneway(ptr::null_mut(), ptr::null_mut(), receiver.as_ptr().cast(), 0) };
}

pub(crate) fn vendor_init() -> u32 {
    // SAFETY: No preconditions. The C shim owns the temporary state.
    unsafe { rb_vendor_init() }
}

pub(crate) fn vendor_set(from: &Task, to: &Task, state: u32) -> u32 {
    // SAFETY: Both references remain valid throughout the synchronous call.
    unsafe { rb_vendor_set(from.as_ptr().cast(), to.as_ptr().cast(), state) }
}

pub(crate) fn vendor_restore(to: &Task, state: u32) {
    // SAFETY: The receiving thread owns a reference to the task.
    unsafe { rb_vendor_restore(to.as_ptr().cast(), state) }
}

pub(crate) fn vendor_message(from: &Task, to: &Task, info: &crate::transaction::TransactionInfo) {
    // SAFETY: Tasks are borrowed for this call. The buffer is an untrusted
    // userspace address in the calling process, accessed only via uaccess.
    unsafe {
        if info.is_reply {
            rb_vendor_reply(from.as_ptr().cast(), to.as_ptr().cast(), info.code);
        } else {
            rb_vendor_trans(from.as_ptr().cast(), to.as_ptr().cast(), info.is_oneway(), info.code,
                            info.data_ptr.as_const_ptr(), info.data_size);
        }
    }
}

pub(crate) fn vendor_alloc(to: &Task, size: usize, remaining: usize) {
    // SAFETY: The target process holds a reference to its group leader.
    unsafe { rb_vendor_alloc(to.as_ptr().cast(), size, remaining) }
}

pub(crate) fn vendor_pending(to: &Task, sync: bool, stack: bool, local: bool) {
    // SAFETY: The process snapshot holds a reference to the task.
    unsafe { rb_vendor_pending(to.as_ptr().cast(), sync, stack, local) }
}
