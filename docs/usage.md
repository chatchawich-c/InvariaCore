# Installation & Quickstart

## Python Installation
```bash
pip install invariacore
```

## White-Box 4-State Attribution Example
```python
import numpy as np
import invariacore as inv

X_healthy = np.column_stack([np.linspace(10, 12, 50)] * 3)
A = np.array([[1.0, -1.0, 0.0], [0.0, 1.0, -1.0]])
edges = [(0, 1, 1.0, 1.0), (1, 2, 1.0, 1.0)]

model = inv.WhiteBoxCyberSEM(edges=edges, a_matrix=A).fit(X_healthy)
report = model.diagnose(np.array([[11.0, 11.0, 35.0]]))[0]
print(report.category, report.compromised_nodes)
```
