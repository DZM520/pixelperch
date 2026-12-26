# Footprint measurements

TM memory = private working set (what Task Manager shows). Private bytes = committed memory incl. graphics driver. CPU = average over the run, as % of all logical CPUs.

> **Status:** the rows below are the original 2026-12-06 samples taken before the 1.4.0 changes; keep them for comparison only. The current build-49 figures live in the README section “内存与功耗” (recorded 2026-12-26 on an i7-13700HX: private memory ~77 MB, working set ~109 MB, idle CPU ~0.08% of one core / ~0.003% across 24 threads over a 20 s idle sample; power was estimated from CPU, not measured with an external meter). Do not merge the two tables: they use different code revisions and labels.

| Label | Date | Seconds | Avg TM memory MB | Max TM memory MB | Avg private bytes MB | Avg CPU % |
|---|---|---|---|---|---|---|
| T3 collapsed idle | 2026-12-06 15:08 | 60 | 24.6 | 24.6 | 48.1 | 0 |
| T4 collapsed idle (after expand) | 2026-12-06 15:19 | 60 | 34.8 | 35.2 | 62.3 | 0.009 |
| T5 idle (poll 100ms, hooks) | 2026-12-06 15:33 | 60 | 29.4 | 29.4 | 53.1 | 0.015 |
| T7 idle, music playing (slim) | 2026-12-06 15:53 | 30 | 37.6 | 38.3 | 63.9 | 0.008 |
| T10 idle (notch shape, restyle) | 2026-12-06 16:23 | 20 | 42.8 | 43.2 | 71.1 | 0 |
