// SPDX-License-Identifier: Apache-2.0

#![allow(dead_code)]

mod cmdline;
mod context;
mod status;
mod timesync;
mod virtio;

use cmdline::Args;
use context::KrunContext;

use clap::Parser;

// <mach/task_policy.h>
const TASK_CATEGORY_POLICY: u32 = 1;
const TASK_DEFAULT_APPLICATION: i32 = 7;

extern "C" {
    fn mach_task_self() -> libc::mach_port_t;
    fn task_policy_set(
        task: libc::mach_port_t,
        flavor: u32,
        policy_info: *mut i32,
        count: u32,
    ) -> libc::c_int;
}

/// A spawned process starts with no task role, and macOS caps its threads at the default QoS
/// class. They then share the CPU equally with any busy process, and under load the guest's
/// frame rate falls by an order of magnitude. Take an application role, which lifts the cap
/// for the threads libkrun raises (the vCPUs, the gpu worker), and run this thread, which runs
/// libkrun's event loop, at the user-initiated class.
fn raise_qos() {
    let mut role = TASK_DEFAULT_APPLICATION;
    unsafe {
        task_policy_set(mach_task_self(), TASK_CATEGORY_POLICY, &mut role, 1);
        libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_USER_INITIATED, 0);
    }
}

fn main() -> Result<(), anyhow::Error> {
    raise_qos();

    // Gather the krun context from the command line arguments and configure the workload
    // accordingly.
    let ctx = KrunContext::try_from(Args::parse())?;

    // Run the workload. If behaving properly, the main thread will not return from this
    // function.
    ctx.run()?;

    Ok(())
}
