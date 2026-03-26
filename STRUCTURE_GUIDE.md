# Structure Guide

- `src/main.rs`: bootstrap
- `src/config.rs`: env config
- `src/app.rs`: router and state wiring
- `src/error.rs`: common API error type
- `src/models.rs`: Mongo metadata model + response shapes
- `src/policy.rs`: upload policy rules
- `src/signing.rs`: signed URL generation/validation
- `src/storage.rs`: upload, fetch, sign, delete workflows

Rules:

- Keep file rules centralized in `policy.rs`
- Keep route handlers thin
- Put all shared failures through `AppError`
- Do not duplicate validation between handlers

