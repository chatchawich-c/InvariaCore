# InvariaCore `v0.2.2` Benchmark Summary

- **Peak RSS:** `28.86 MiB` (Budget `<= 150.0 MiB`)

| Suite | Engine | p50 (ms) | p99 (ms) | Metric |
| :--- | :--- | :--- | :--- | :--- |
| CPS/SCADA SheafGuard + Attribute | `InvariaCore-DL` | `0.031` | `0.045` | `edge1=289.0` |
| Finance Mule + Macro Cash (M*V=P*Y) | `InvariaCore` | `0.001` | `0.011` | `alert=True, witness=1.36, peak=3.45` |
| Audit ID-Recycling + Tripartite H^1 + Nash | `InvariaCore` | `0.001` | `0.002` | `alert=True, H1=8100.0, adv_payoff=-0.25` |
| Audit/Finance Detection Proxy | `SQL Rule-Based` | `0.007` | `0.013` | `static_rule` |
| Audit/Finance Detection Proxy | `XGBoost` | `31.716` | `52.304` | `baseline` |
| Audit/Finance Detection Proxy | `LightGBM` | `29.871` | `48.369` | `baseline` |
| Audit/Finance Detection Proxy | `CatBoost` | `53.938` | `78.283` | `baseline` |
| Audit/Finance Detection Proxy | `NGBoost` | `131.766` | `135.542` | `baseline` |
