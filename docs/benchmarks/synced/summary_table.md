# InvariaCore `v0.2.2` Benchmark Summary

- **Peak RSS:** `186.8 MiB` (Budget `<= 150.0 MiB`)

| Suite | Engine | Fit (ms) | Infer p50 (ms) | Infer p99 (ms) | Metric (Accuracy / Error / Guarantee) |
| :--- | :--- | ---: | ---: | ---: | :--- |
| StealthID+HeavyUser | `InvariaCore (H1-Proxy)` | `138.209` | `0.364` | `0.910` | `Prec=0.907, Rec=0.951, F1=0.929, AUC=0.996, FAR=0.025` |
| StealthID+HeavyUser | `SQL Rule-Based` | `0.000` | `0.015` | `0.016` | `Prec=0.390, Rec=0.709, F1=0.503, AUC=0.781, FAR=0.287` |
| StealthID+HeavyUser | `XGBoost` | `66.007` | `0.477` | `0.834` | `Prec=0.889, Rec=0.932, F1=0.910, AUC=0.994, FAR=0.030` |
| StealthID+HeavyUser | `LightGBM` | `110.389` | `2.113` | `12.635` | `Prec=0.905, Rec=0.922, F1=0.913, AUC=0.995, FAR=0.025` |
| StealthID+HeavyUser | `CatBoost` | `175.340` | `0.592` | `0.978` | `Prec=0.906, Rec=0.932, F1=0.919, AUC=0.995, FAR=0.025` |
