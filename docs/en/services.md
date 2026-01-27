---
icon: lucide/cloud
---

# Supported Services

List of all Google Cloud Platform services supported by `gopen`.

## Current Services

### BigQuery

**Data warehouse and analytics**

- **Command**: `gopen bigquery [project]`
- **Aliases**: `bq`
- **Console Path**: `/bigquery`
- **API Docs**: [cloud.google.com/bigquery/docs](https://cloud.google.com/bigquery/docs)

```bash
gopen bq my-project
gopen bigquery my-project
gopen --open-api bq
```

---

### Cloud Run

**Serverless containers**

- **Command**: `gopen run [project]`
- **Aliases**: `cloudrun`
- **Console Path**: `/run`
- **API Docs**: [cloud.google.com/run/docs](https://cloud.google.com/run/docs)

```bash
gopen run my-project
gopen cloudrun my-project
gopen --open-api run
```

---

### IAM & Admin

**Identity and access management**

- **Command**: `gopen iam [project]`
- **Aliases**: None
- **Console Path**: `/iam-admin`
- **API Docs**: [cloud.google.com/iam/docs](https://cloud.google.com/iam/docs)

```bash
gopen iam my-project
gopen --open-api iam
```

---

### Cloud Storage

**Object storage**

- **Command**: `gopen storage [project]`
- **Aliases**: `gcs`
- **Console Path**: `/storage/browser`
- **API Docs**: [cloud.google.com/storage/docs](https://cloud.google.com/storage/docs)

```bash
gopen gcs my-project
gopen storage my-project
gopen --open-api storage
```

---

### Cloud Logging

**Log management and analysis**

- **Command**: `gopen logs [project]`
- **Aliases**: None
- **Console Path**: `/logs/viewer`
- **API Docs**: [cloud.google.com/logging/docs](https://cloud.google.com/logging/docs)

```bash
gopen logs my-project
gopen --open-api logs
```

---

### Dashboard (Home)

**Project overview and dashboard**

- **Command**: `gopen dashboard [project]` or `gopen [project]`
- **Aliases**: `home`
- **Console Path**: `/home/dashboard`
- **API Docs**: N/A

```bash
gopen
gopen home my-project
gopen dashboard my-project
```

---

## Service Aliases

Quick reference for all aliases:

| Alias | Full Name | Service |
|-------|-----------|---------|
| `bq` | `bigquery` | BigQuery |
| `cloudrun` | `run` | Cloud Run |
| `gcs` | `storage` | Cloud Storage |
| `home` | `dashboard` | Dashboard |

All service names and aliases are **case-insensitive**:

```bash
gopen bq          # Works
gopen BQ          # Also works
gopen BigQuery    # Works too
```

## URL Format

All services open using this URL pattern:

```
https://console.cloud.google.com/<service-path>?project=<project-id>
```

Examples:

- BigQuery: `https://console.cloud.google.com/bigquery?project=my-project`
- Cloud Run: `https://console.cloud.google.com/run?project=my-project`
- Storage: `https://console.cloud.google.com/storage/browser?project=my-project`

## Requesting New Services

Want to add more services? Here's how:

### Check Available Services

To see if a service can be added, visit:

```
https://console.cloud.google.com/<service-name>?project=your-project
```

If it works, the service can be added to `gopen`!

### Submit a Request

Open an issue on GitHub:

1. Go to [github.com/jrfk/gopen/issues](https://github.com/jrfk/gopen/issues)
2. Click "New Issue"
3. Use this template:

```markdown
**Service Name**: Compute Engine
**Console Path**: /compute/instances
**Proposed Command**: gopen compute
**Proposed Alias**: gce
**API Docs URL**: https://cloud.google.com/compute/docs
```

### Contribute

Or submit a pull request! See [Development Guide](development.md) for instructions.

## Planned Services

Services planned for future releases:

- Compute Engine (`gopen compute`, `gce`)
- Kubernetes Engine (`gopen gke`)
- Cloud Functions (`gopen functions`)
- Cloud SQL (`gopen sql`)
- Pub/Sub (`gopen pubsub`)
- Artifact Registry (`gopen artifacts`)
- Secret Manager (`gopen secrets`)
- Monitoring (`gopen monitoring`)
- Billing (`gopen billing`)

## Service Coverage Goals

**Current**: 6 services
**Goal**: Cover all major GCP services

The roadmap is to support:

1. **Core services** (compute, storage, networking) - Q1 2024
2. **Data & AI services** (BigQuery, AI Platform, Dataflow) - Q2 2024
3. **Developer tools** (Cloud Build, Source Repositories) - Q2 2024
4. **Management & operations** (Monitoring, Logging, Billing) - Q3 2024
5. **Full coverage** (all console services) - Q4 2024

## API Documentation

All services have API documentation accessible via:

```bash
gopen --open-api <service>
```

This opens the official Google Cloud documentation in your browser.

## Next Steps

- [Usage Guide](usage.md) - Learn how to use these services
- [Configuration](configuration.md) - Set up your default project
- [Development](development.md) - Add new services yourself
