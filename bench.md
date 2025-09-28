# first run:
[I]  ~/f/md5-perf  master  hyperfine 'md5sum test' 'target/release/md5-perf test'                    20:17:59
Benchmark 1: md5sum test
  Time (mean ± σ):       1.6 ms ±   0.1 ms    [User: 0.9 ms, System: 0.8 ms]
  Range (min … max):     1.4 ms …   2.3 ms    814 runs

  Warning: Command took less than 5 ms to complete. Note that the results might be inaccurate because hyperfine
 can not calibrate the shell startup time much more precise than this limit. You can try to use the `-N`/`--she
ll=none` option to disable the shell completely.

Benchmark 2: target/release/md5-perf test
  Time (mean ± σ):     811.0 µs ± 120.6 µs    [User: 399.8 µs, System: 643.4 µs]
  Range (min … max):   527.8 µs … 1194.8 µs    1105 runs

  Warning: Command took less than 5 ms to complete. Note that the results might be inaccurate because hyperfine
 can not calibrate the shell startup time much more precise than this limit. You can try to use the `-N`/`--she
ll=none` option to disable the shell completely.

Summary
  target/release/md5-perf test ran
    2.03 ± 0.34 times faster than md5sum test


# second run:

I]  ~/f/md5-perf  master  hyperfine 'md5sum test' 'target/release/md5-perf test'                      20:30:14
Benchmark 1: md5sum test
  Time (mean ± σ):       1.6 ms ±   0.1 ms    [User: 1.1 ms, System: 0.6 ms]
  Range (min … max):     1.3 ms …   2.0 ms    824 runs

  Warning: Command took less than 5 ms to complete. Note that the results might be inaccurate because hyperfine can not calibrate the shell startup time much more precise than this limit. You can try to use the `-N`/`--shell=none` option to disable the shell completely.

Benchmark 2: target/release/md5-perf test
  Time (mean ± σ):     719.4 µs ± 107.4 µs    [User: 600.7 µs, System: 365.6 µs]
  Range (min … max):   447.4 µs … 1071.9 µs    1098 runs

  Warning: Command took less than 5 ms to complete. Note that the results might be inaccurate because hyperfine can not calibrate the shell startup time much more precise than this limit. You can try to use the `-N`/`--shell=none` option to disable the shell completely.

Summary
  target/release/md5-perf test ran
    2.18 ± 0.36 times faster than md5sum test




# third run (unoptimized)
[I]  ~/f/md5-perf  master  hyperfine 'md5sum test' 'target/release/md5-perf test'                      20:31:42
Benchmark 1: md5sum test
  Time (mean ± σ):       1.6 ms ±   0.1 ms    [User: 1.0 ms, System: 0.8 ms]
  Range (min … max):     1.3 ms …   2.1 ms    803 runs

  Warning: Command took less than 5 ms to complete. Note that the results might be inaccurate because hyperfine can not calibrate the shell startup time much more precise than this limit. You can try to use the `-N`/`--shell=none` option to disable the shell completely.

Benchmark 2: target/release/md5-perf test
  Time (mean ± σ):     778.6 µs ± 116.5 µs    [User: 433.7 µs, System: 598.9 µs]
  Range (min … max):   502.5 µs … 1162.5 µs    1073 runs

  Warning: Command took less than 5 ms to complete. Note that the results might be inaccurate because hyperfine can not calibrate the shell startup time much more precise than this limit. You can try to use the `-N`/`--shell=none` option to disable the shell completely.

Summary
  target/release/md5-perf test ran
    2.09 ± 0.35 times faster than md5sum test
