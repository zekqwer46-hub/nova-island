# Local validation · 0.1.0 preview

CachyOS, Plasma 6.8.4 / KWin Wayland, Qt 6.12.1, Rust Stable 1.101.0, Intel integrated graphics, one 1920×1080 display at 60 Hz and 100% scale. Release build with thin LTO. These are individual local runs, not guarantees.

- Seven Rust tests cover spring time steps, presentation states, lock visibility, task completion, network reset, config and IPC validation. Also ran rustfmt, Clippy, release build and desktop-file-validate.
- Manually inspected the layer surface, expanded dashboard, live CPU, RAM, network, disk, temperature and battery readings, preferences, compact and split states. Verified notification delivery with notify-send using a temporary private config, timer completion, and hide/restore via game IPC.
- After profiling, corrected the spring clock so idle wall time is no longer applied to the first animation frame. The final run toggled the panel ten times at 700 ms intervals. Of 287 paint intervals, 10 included gaps of at least 120 ms and were excluded. For the other 277 intervals, median was 16.91 ms, p95 17.79 ms and maximum 64.49 ms. One exceeded 30 ms. Paint callbacks do not measure display presentation. Use NOVA_PROFILE=1 and read paint records from stderr or the user journal.
- Final run took 229 ms from process launch until IPC first reported visible. This includes Qt initialization, with warm filesystem caches. It is not a cold boot or first pixel measurement.
- Before optimization an idle run reported 42,812 KiB RSS after interacting with the dashboard. The process CPU ticks were unchanged over 20 seconds. The profiler had no counted events for that sample. Later builds reduced background work by omitting inactive graph history and lowering timer refresh rates. Different memory mappings and page residency limit direct comparisons.
- Final 20.007 s idle interval after ten transitions recorded 0.93 ms task-clock:u in perf stat (about 0.005% of one core in user mode), unchanged /proc ticks, 19,428 KiB RSS and 6,838 KiB PSS. Other release runs reached 52,696–66,952 KiB idle RSS. The 10–30 MiB goal is not consistently met. Memory pressure was not controlled.

## Still to verify

No second display, fractional/high-DPI hardware or high refresh display was available. No suspend, hibernate, lock, desktop-switching, panel auto-hide, sustained soak, GPU utilization or game benchmarks were run. Fullscreen IPC was tested without running a game. The optional KWin helper, GameMode, individual player transport controls, notification actions, hardware changes and global shortcuts need end-to-end testing. Native rendering uses Qt raster painting and KWin composition. No claim of GPU-accelerated custom drawing.
