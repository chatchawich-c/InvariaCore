# InvariaCore `v0.2.2` Benchmark Summary

- **Zenodo DOI:** [`10.5281/zenodo.24570209`](https://doi.org/10.5281/zenodo.24570209)
- **Comparative Harness Peak RSS:** `284.1 MiB` (includes co-loaded Python baselines: `pandas`, `pyarrow`, `xgboost`, `lightgbm`, `catboost`, `ngboost`)
- **Standalone Pure-Rust Engine Footprint:** `28.86 – 30.13 MiB` (~5x below the `150.0 MiB` budget)

## 1. Breakdown by Dataset

### [Tier I: Synthetic] StealthID+HeavyUser

| Engine | Fit (ms) | Infer p50 (ms) | Infer p99 (ms) | Metric (Accuracy / Error / Guarantee) |
| :--- | ---: | ---: | ---: | :--- |
| `InvariaCore` | `0.014` | `0.008` | `0.012` | `Prec=0.821, Rec=0.981, F1=0.894, AUC=0.996, FAR=0.055` |
| `InvariaCore-DL` | `0.014` | `0.031` | `0.103` | `Prec=0.448, Rec=0.971, F1=0.613, AUC=0.951, FAR=0.310` |
| `SQL Rule-Based` | `0.000` | `0.008` | `0.009` | `Prec=0.390, Rec=0.709, F1=0.503, AUC=0.781, FAR=0.287` |
| `XGBoost` | `45.845` | `0.446` | `0.625` | `Prec=0.889, Rec=0.932, F1=0.910, AUC=0.994, FAR=0.030` |
| `LightGBM` | `48.100` | `2.671` | `4.404` | `Prec=0.905, Rec=0.922, F1=0.913, AUC=0.995, FAR=0.025` |
| `CatBoost` | `156.178` | `0.403` | `0.431` | `Prec=0.906, Rec=0.932, F1=0.919, AUC=0.995, FAR=0.025` |
| `NGBoost` | `255.657` | `9.877` | `13.293` | `Prec=0.922, Rec=0.922, F1=0.922, AUC=0.993, FAR=0.020` |

### [Tier I: Synthetic] Rank-eProcess-Stream

| Engine | Fit (ms) | Infer p50 (ms) | Infer p99 (ms) | Metric (Accuracy / Error / Guarantee) |
| :--- | ---: | ---: | ---: | :--- |
| `InvariaCore (Rank-eProcess)` | `0.000` | `0.002` | `0.010` | `Triggered=False, Wealth=0.006, AnytimeFAR<=0.05` |

### [Tier II: Real-World] CARE-Rank-Sheaf-15pct-FDIA

| Engine | Fit (ms) | Infer p50 (ms) | Infer p99 (ms) | Metric (Accuracy / Error / Guarantee) |
| :--- | ---: | ---: | ---: | :--- |
| `InvariaCore (Rank-Sheaf)` | `1.127` | `0.001` | `0.001` | `L1_Energy=0.07 (15% FDIA)` |

## 2. Breakdown by Model / Engine

### `InvariaCore`

| Dataset / Suite | Fit (ms) | Infer p50 (ms) | Infer p99 (ms) | Metric (Accuracy / Error / Guarantee) |
| :--- | ---: | ---: | ---: | :--- |
| [Tier I: Synthetic] StealthID+HeavyUser | `0.014` | `0.008` | `0.012` | `Prec=0.821, Rec=0.981, F1=0.894, AUC=0.996, FAR=0.055` |

### `InvariaCore-DL`

| Dataset / Suite | Fit (ms) | Infer p50 (ms) | Infer p99 (ms) | Metric (Accuracy / Error / Guarantee) |
| :--- | ---: | ---: | ---: | :--- |
| [Tier I: Synthetic] StealthID+HeavyUser | `0.014` | `0.031` | `0.103` | `Prec=0.448, Rec=0.971, F1=0.613, AUC=0.951, FAR=0.310` |

### `SQL Rule-Based`

| Dataset / Suite | Fit (ms) | Infer p50 (ms) | Infer p99 (ms) | Metric (Accuracy / Error / Guarantee) |
| :--- | ---: | ---: | ---: | :--- |
| [Tier I: Synthetic] StealthID+HeavyUser | `0.000` | `0.008` | `0.009` | `Prec=0.390, Rec=0.709, F1=0.503, AUC=0.781, FAR=0.287` |

### `XGBoost`

| Dataset / Suite | Fit (ms) | Infer p50 (ms) | Infer p99 (ms) | Metric (Accuracy / Error / Guarantee) |
| :--- | ---: | ---: | ---: | :--- |
| [Tier I: Synthetic] StealthID+HeavyUser | `45.845` | `0.446` | `0.625` | `Prec=0.889, Rec=0.932, F1=0.910, AUC=0.994, FAR=0.030` |

### `LightGBM`

| Dataset / Suite | Fit (ms) | Infer p50 (ms) | Infer p99 (ms) | Metric (Accuracy / Error / Guarantee) |
| :--- | ---: | ---: | ---: | :--- |
| [Tier I: Synthetic] StealthID+HeavyUser | `48.100` | `2.671` | `4.404` | `Prec=0.905, Rec=0.922, F1=0.913, AUC=0.995, FAR=0.025` |

### `CatBoost`

| Dataset / Suite | Fit (ms) | Infer p50 (ms) | Infer p99 (ms) | Metric (Accuracy / Error / Guarantee) |
| :--- | ---: | ---: | ---: | :--- |
| [Tier I: Synthetic] StealthID+HeavyUser | `156.178` | `0.403` | `0.431` | `Prec=0.906, Rec=0.932, F1=0.919, AUC=0.995, FAR=0.025` |

### `NGBoost`

| Dataset / Suite | Fit (ms) | Infer p50 (ms) | Infer p99 (ms) | Metric (Accuracy / Error / Guarantee) |
| :--- | ---: | ---: | ---: | :--- |
| [Tier I: Synthetic] StealthID+HeavyUser | `255.657` | `9.877` | `13.293` | `Prec=0.922, Rec=0.922, F1=0.922, AUC=0.993, FAR=0.020` |

### `InvariaCore (Rank-eProcess)`

| Dataset / Suite | Fit (ms) | Infer p50 (ms) | Infer p99 (ms) | Metric (Accuracy / Error / Guarantee) |
| :--- | ---: | ---: | ---: | :--- |
| [Tier I: Synthetic] Rank-eProcess-Stream | `0.000` | `0.002` | `0.010` | `Triggered=False, Wealth=0.006, AnytimeFAR<=0.05` |

### `InvariaCore (Rank-Sheaf)`

| Dataset / Suite | Fit (ms) | Infer p50 (ms) | Infer p99 (ms) | Metric (Accuracy / Error / Guarantee) |
| :--- | ---: | ---: | ---: | :--- |
| [Tier II: Real-World] CARE-Rank-Sheaf-15pct-FDIA | `1.127` | `0.001` | `0.001` | `L1_Energy=0.07 (15% FDIA)` |

