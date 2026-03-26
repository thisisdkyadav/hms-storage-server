# Design Notes

- `Axum + Tokio` is the default stack for readability and performance.
- Uploads are internal only. HMS backends stay responsible for user auth/authz.
- Files are addressed by opaque `media://<file_id>` references.
- Browser reads use signed URLs. Internal reads use the internal API key.
- Metadata is separate from business data and stored in a dedicated Mongo database.
- File bytes live on disk under `data/<policy>/<yyyy>/<mm>/<shard>/<file>`.

