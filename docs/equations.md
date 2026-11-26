# Mathematical Foundations

## 1. 6-Layer Cyber-Physical Defense Engine
- **Layer 0 — Graph Laplacian Drift Filter:**
  $$\mathbf{x}_{\text{common}}(t) = \exp(-\tau \mathbf{L}_G)\mathbf{x}(t), \qquad \mathbf{x}_{\text{local}}(t) = \mathbf{x}(t) - \mathbf{x}_{\text{common}}(t)$$
- **Layer 1 — Thermal Residual & Switching Luenberger Observer:**
  $$\frac{d\hat{T}}{dt} = \frac{P_{\text{loss}} - h_{\text{loss}}(\hat{T} - T_{\text{amb}})}{C_{\text{th}}} + L(1 - \mathbb{I}_{\text{FDIA}})(T_{\text{meas}} - \hat{T})$$
- **Layer 2 — Cellular Sheaf Dirichlet Energy:**
  $$E_{\mathcal{F}}(\mathbf{x}_t) = \mathbf{x}_t^\top \mathbf{L}_{\mathcal{F}}(\theta)\mathbf{x}_t = \sum_{e=(u,v)} \|\mathbf{F}_{u \unlhd e}\mathbf{x}_u - \mathbf{F}_{v \unlhd e}\mathbf{x}_v\|_2^2$$
- **Layer 3 — 7-SI Conservation & Cumulative Witness:**
  $$\mathbf{r}_{\text{SI}}(t) = \mathbf{A}\mathbf{x}(t), \qquad W_i(t) = \lambda W_i(t-1) + |r_{\text{SI},i}(t)|$$
- **Layer 4 — \(\mathcal{O}(1)\) Sliding Goertzel & Cyber Disconnect:**
  $$\mathcal{S}_{\omega_n} = \frac{P(\omega_n)}{\frac{1}{2}(P(0.40\omega_n) + P(1.75\omega_n)) + \epsilon}, \qquad u_{\text{safe}}[n] = (1 - \mathbb{I}_{\text{atk}}[n]) H_{\text{notch}}(z) u_{\text{ctrl}}[n]$$
- **Layer 5 & 6 — Online ACI & Mixed-Strategy Nash (MWU):**
  $$\alpha_{t+1} = \alpha_t + \gamma(\alpha - \text{err}_t), \qquad p_i^{(t+1)} = \frac{p_i^{(t)} \exp(-\eta \ell_i^{(t)})}{\sum_j p_j^{(t)} \exp(-\eta \ell_j^{(t)})}$$

## 2. Physics-Informed Invariance Operators
- **Arrhenius CTD:** \(D_{\text{CTD}}(t) = \int_0^t \exp\!\left(-\frac{E_a}{R}\left(\frac{1}{T(\tau)} - \frac{1}{T_{\text{ref}}}\right)\right) d\tau\)
- **Betz Residual:** \(\mathcal{R}_{\text{aero}} = \frac{1}{N}\sum_{i=1}^N \max(0, \hat{P}_i - \frac{16}{27}\cdot\frac{1}{2}\rho_i A v_i^3)^2\)
- **Cyclic \(SO(2)\) Yaw:** \(\Delta\theta = \operatorname{atan2}(\sin(\theta_w - \theta_n), \cos(\theta_w - \theta_n)),\; \eta_{\text{yaw}} = \cos^p(\Delta\theta)\)
