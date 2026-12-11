# Provenance and publication scope

Modified 2026-12-11 by the Vice Knights project. The patch is offered under GNU GPL v3 or later; existing copyright, license and attribution notices are retained. `LICENSE` is the unmodified license text supplied with the review export.

The source is based on VIctory/ReVIctory community work, not an original engine written by Vice Knights. The local workspace manifest identifies GPL-3.0-or-later. The existing `hwrt.rs` header explicitly attributes the native hardware ray-tracing work to Leslie-d-a/VIctory-NVIDIA-HWRT (61e389e0, 5f55bca8, hwrt branch 7fdb87fa), with original contributions from dakisback2/VIctory-Nvidia-Linux (ecc49d5b, 72f8316a). Those attributions are preserved in the modified source.

Related public repositories:
- https://github.com/ReTerryDavis/ReVIctory
- https://github.com/Leslie-d-a/VIctory-NVIDIA-HWRT
- https://github.com/dakisback2/VIctory-Nvidia-Linux

Local base: `4f246026c805097d56e85a568df0808fa7344e7c`. The supplied source archive's revision receipt agrees with the review export. Its seven affected preimages match the patch's Git object IDs exactly. The public ReTerryDavis/ReVIctory commit lookup did not find that exact SHA on 2026-12-11. The local history begins at snapshot commit `d9d7f1a`, followed by `4bee606`, `833e2b3`, and `4f24602`. The original local repository had no configured remote. The exact public ancestor, full dependency provenance and compatibility with the current upstream head have not been established.

This is a patch-only source contribution, not a standalone fork. The GPL-covered modifications are offered under the same license; the local baseline itself is not distributed here. The unresolved ancestry limits independent reproducibility; rebase and verify against an authorized public upstream checkout before submitting a merge-ready pull request. The entire local checkout and its history are deliberately excluded. No proprietary game assets, executable, encryption keys, debug dumps, raw user logs, or private configuration files are included. No secret scan can guarantee the absence of sensitive material; the review checked the patch's file list and obvious credential/path patterns in added lines.

The Vice Knights contribution includes diagnostics and regression coverage, not a claim of authorship of the pre-existing GPU backend. No affiliation with upstream maintainers, GPU vendors, console manufacturers, or game publishers is claimed.

R4.2 adds only a diagnostic modification to hwrt.rs on top of R4.1. The incremental patch preimage matches the R4.1 postimage Git blob. The supplied Windows validation log confirms the installed source hash, successful hardware runs and regression. The exact upstream ancestry remains unresolved. The benchmark CSV contains selected numerical receipts only.
