# InvariaCore `v0.2.2` Benchmark Summary

- **Peak RSS:** `281.7 MiB` (Budget `<= 150.0 MiB`)

| Suite | Engine | Fit (ms) | Infer p50 (ms) | Infer p99 (ms) | Metric (Accuracy / Error / Guarantee) |
| :--- | :--- | ---: | ---: | ---: | :--- |
| [Tier I: Synthetic] StealthID+HeavyUser | `InvariaCore` | `0.018` | `0.012` | `0.023` | `Prec=0.821, Rec=0.981, F1=0.894, AUC=0.996, FAR=0.055` |
| [Tier I: Synthetic] StealthID+HeavyUser | `InvariaCore-DL` | `0.903` | `0.045` | `0.052` | `Prec=0.448, Rec=0.971, F1=0.613, AUC=0.951, FAR=0.310` |
| [Tier I: Synthetic] StealthID+HeavyUser | `SQL Rule-Based` | `0.000` | `0.008` | `0.062` | `Prec=0.390, Rec=0.709, F1=0.503, AUC=0.781, FAR=0.287` |
| [Tier I: Synthetic] StealthID+HeavyUser | `XGBoost` | `251.349` | `0.451` | `15.391` | `Prec=0.889, Rec=0.932, F1=0.910, AUC=0.994, FAR=0.030` |
| [Tier I: Synthetic] StealthID+HeavyUser | `LightGBM` | `258.946` | `5.462` | `8.361` | `Prec=0.905, Rec=0.922, F1=0.913, AUC=0.995, FAR=0.025` |
| [Tier I: Synthetic] StealthID+HeavyUser | `CatBoost` | `329.994` | `0.390` | `0.419` | `Prec=0.906, Rec=0.932, F1=0.919, AUC=0.995, FAR=0.025` |
| [Tier I: Synthetic] StealthID+HeavyUser | `NGBoost` | `303.349` | `11.724` | `14.462` | `Prec=0.922, Rec=0.922, F1=0.922, AUC=0.993, FAR=0.020` |
