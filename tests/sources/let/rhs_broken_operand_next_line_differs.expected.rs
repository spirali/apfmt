fn cpu_usage() -> (f64, f64) {
    let user_us =
        ((user_time.dwHighDateTime as u64) << 32 | user_time.dwLowDateTime as u64) as f64 / 10.0;
    let system_us =
        ((kernel_time.dwHighDateTime as u64) << 32 | kernel_time.dwLowDateTime as u64) as f64
            / 10.0;
    (user_us, system_us)
}

fn click_new_pane() {
    let new_pane_column =
        display_column_of(&status_bar, "New Pane").expect("new pane button is on the status bar")
            + 1;
}

impl ReadPoolCpuTimeTracker {
    fn update(&mut self) {
        let total_thread_usage_per_sec =
            (total_thread_time - self.prev_total_task_handling_time_us) as f64
                / duration.as_micros() as f64;
    }
}

fn find_bucket() {
    while encoded_lower_bound < encoded_upper_bound {
        let bucket =
            (get_bucket_pos_f64(val, hist_req_data.req.interval, hist_req_data.offset) as i64
                - base_pos) as usize;
    }
}

fn prune() {
    match x {
        _ => {
            let original_key_output_name: PlSmallStr =
                if schema_left.contains(rhs_input_key.as_str())
                    && !coalesced_to_right.contains(rhs_input_key.as_str())
                {
                    format_pl_smallstr!("{}{}", rhs_input_key, options.args.suffix())
                } else {
                    rhs_input_key.clone()
                };
        }
    }
}

impl AutoSplitController {
    fn is_unified_read_pool_busy(&self) -> bool {
        let unified_read_pool_cpu_overload_threshold =
            self.max_unified_read_pool_thread_count as f64
                * self
                    .cfg
                    .unified_read_pool_thread_cpu_overload_threshold_ratio;
    }
}
