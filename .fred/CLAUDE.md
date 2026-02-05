# Fred Intelligence Data

This folder contains AI-generated codebase intelligence from [Fred](https://github.com/anthropics/fred).
Use this data to make informed decisions when modifying code.

**Repository:** `/Users/eckhartdiestel/Desktop/Coding_Projects/SnapText`

## Quick Reference

### Before Modifying a File

1. **Check `labels.json`** for the file's classification:
   ```
   ROLE.EFFECT.STABILITY
   ```

   | Label | Meaning | Risk |
   |-------|---------|------|
   | `CTRL` | Controller - orchestrates other components | Medium-High |
   | `DATA` | Data layer - models, schemas, migrations | Medium |
   | `UTIL` | Utility - isolated helpers | Low |
   | `VIEW` | UI component - frontend elements | Low-Medium |
   | `SERVICE` | External integration - APIs, auth, I/O | High |
   | `IO` | Has side effects (network, disk, DB) | Higher |
   | `PURE` | No side effects, deterministic | Lower |
   | `STB` | Stable - rarely changes, others depend on it | Higher |
   | `VOL` | Volatile - changes frequently | Lower |

2. **Check enrichment fields** in each file's label entry:

   | Field | What It Tells You |
   |-------|-------------------|
   | `risk_score` (0-10) | Combined risk from all factors |
   | `fan_in` / `fan_out` | Import graph impact radius |
   | `co_changes` | Files that frequently change together in commits |
   | `primary_author` / `author_count` | Who owns this file |
   | `orphaned` | Sole author is no longer active |
   | `stale` / `days_since_last_change` | File hasn't been touched recently |
   | `has_tests` | Whether test files were detected |
   | `commit_count_90d` | Git commits in last 90 days |

3. **Check `dependencies.json`** for impact analysis:
   - **fan_in** (>5 = medium, >10 = high): Many files import this file
   - **fan_out** (>15): This file imports many things (possible god-object)
   - **cycles**: Circular dependencies that need refactoring

### Risk Assessment Matrix

| Pattern | Risk Level | Recommended Action |
|---------|------------|-------------------|
| `*.IO.STB` + fan_in > 5 | **High** | Extra review, check all dependents |
| `CTRL.*.*` + fan_in > 3 | **Medium-High** | Review cascade effects |
| `SERVICE.IO.*` | **High** | Check external impacts, auth, rate limits |
| `UTIL.PURE.*` | **Low** | Safe for quick changes |
| `*.*.VOL` | **Lower** | File changes often, less risk |
| `orphaned` = true | **Medium-High** | No active owner to review changes |
| `stale` = true + fan_in > 2 | **Medium-High** | Stale code with dependents |
| `author_count` >= 5 | **Medium** | Diffuse ownership, coordinate carefully |
| Any file with cycles | **High** | Consider refactoring first |

### Example Usage

```python
# Before editing src/api/auth.py, check:
# 1. Label: CTRL.IO.STB (controller, has I/O, stable API)
# 2. Fan-in: 12 (12 files depend on this!)
# 3. Action: Be very careful, changes affect many files
```

## Files

- `labels.json` - File classifications (auto-updated)
- `dependencies.json` - Import graph with fan-in/fan-out metrics
- `CLAUDE.md` - This file (instructions for AI agents)

## Querying Fred Intelligence (MCP)

If the Fred MCP server is configured, you can query intelligence data live instead of reading JSON files.

### Available Tools

| Tool | Description |
|------|-------------|
| `query` | Universal query using selector syntax (preferred) |
| `get_file_labels` | Get labels for specific files or filter by role/effect/stability |
| `get_dependencies` | Get import graph and dependents for a file |
| `get_high_impact_files` | Find files with high fan-in or fan-out |
| `check_cycles` | Detect circular dependencies |
| `assess_change_risk` | Combined risk assessment before modifying files |
| `assess_proposed_changes` | Risk assessment for planned creates/modifies/deletes |
| `refresh_labels` | Re-run the full intelligence pipeline |
| `search_memory_by_file` | Get labels and historical session context for a file |

### Query Selector Syntax

The `query` tool accepts selectors in the format `namespace.domain[.qualifier]`:

**File queries** — filter by structural labels:

| Selector | Returns |
|----------|---------|
| `file.CTRL.*` | All controller files |
| `file.CTRL.IO.*` | Controllers with IO side effects |
| `file.SERVICE.*` | All external service integrations |
| `file.*.IO.STB` | All stable files with IO |

**Database queries** — computed intelligence:

| Selector | Returns |
|----------|---------|
| `db.labels.high_risk` | Files with risk_score >= 7 |
| `db.labels.no_tests` | Files without test coverage |
| `db.labels.stale` | Files unchanged in 180+ days |
| `db.labels.orphaned` | Files with inactive sole author |
| `db.labels.high_churn` | Files with >10 commits in 90 days |
| `db.deps.cycles` | Circular dependencies |
| `db.deps.high_fan_in` | Files with many dependents (>= 5) |
| `db.deps.high_fan_out` | Files with many imports (>= 10) |

### Usage Examples

```
# Before modifying a file - check its risk and dependents
assess_change_risk with files=["src/api/auth.py"]

# Find all high-risk files without tests
query with selector="db.labels.no_tests"

# Check what imports a specific file
get_dependencies with file="src/api/auth.py"

# Find circular dependencies
query with selector="db.deps.cycles"

# Get labels + historical context for a file
search_memory_by_file with file_path="src/api/auth.py"
```

## Keeping Intelligence Fresh

**You MUST call the `refresh_labels` MCP tool in these situations:**

1. **At session start** — if `labels.json` is older than 24 hours (check the `updated_at` field),
   call `refresh_labels` before reading the data.
2. **After creating or deleting files** — the label set is now stale.
3. **After significant refactors** — import relationships have likely changed.
4. **Before high-risk modifications** — if you are about to change a file with
   `risk_score` >= 7 or `fan_in` >= 5, refresh first to ensure you have current data.

The `refresh_labels` MCP tool runs the full pipeline (labels + dependencies + enrichment)
directly. It does not require a running server or Temporal.

**Fallback (if MCP is unavailable):**
```bash
curl -X POST "http://localhost:4000/api/labels/temporal-refresh" \
  -H "Content-Type: application/json" \
  -d '{"repo_root": "/Users/eckhartdiestel/Desktop/Coding_Projects/SnapText"}'
```

---
*Generated by Fred - Last updated: 2026-02-05 16:39 UTC*
