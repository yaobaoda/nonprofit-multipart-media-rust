# Multipart media intake for nonprofit reporting

This Rust example accepts a large campaign media file as a donor receipt, chooses fixed-size parts, and exposes the storage calls an async service needs. The executable is deliberately small; the library holds the request boundary and typed errors.

## Start with the maintainer command

```bash
export INFRAI_API_KEY=your-key
cargo test --offline
./scripts/run-demo.sh
```

The test feeds a 8 MiB + 1 byte receipt and expects two 8 MiB parts. The demo prints the same decision for a 17 MiB campaign file. The key is read from `INFRAI_API_KEY`; it is never stored in source.

## Repository shape

`src/lib.rs` models one observable workflow: a receipt becomes an `UploadPlan`, then `InfraiClient` can create the bucket, create a multipart upload, presign each part, and complete it. The public methods are `async` so an HTTP runtime can own concurrency and cancellation.

The bucket setup is an explicit first operation:

```text
POST /v1/storage/bucket/create
{ "name": "nonprofit-media" }
```

The multipart sequence is:

```text
POST /v1/storage/multipart/create/{bucket}
POST /v1/storage/multipart/presign_part/{upload_id}/{part_number}
POST /v1/storage/multipart/complete/{upload_id}
```

`bucket`, `upload_id`, and `part_number` are path segments where shown. The request bodies use `key`, `content_type`, `upload_id`, `part_number`, `parts`, and client-supplied `idempotency_key` values. A worker would PUT each presigned part URL and retain its returned part record before completion.

## Architecture decision record

Decision: use multipart upload with a fixed 8 MiB part size and a stable receipt identifier as the retry key.

Options considered:

* A single object PUT is easy to read but makes a long transfer one retry unit.
* A service-proxied upload keeps the client simple but puts media bytes and connection lifetime on the application.
* Multipart upload separates part transfer from completion, lets a worker retry one part, and leaves the final state transition explicit.

The last option fits donor receipts and campaign reporting because the service can record the receipt identifier, part count, and completion result. The one real operational gotcha is setup order: create the bucket during service initialization before creating any upload.

## Request boundary

The client reads the `{ok, data, error, metadata}` envelope before treating a response as successful. An error envelope becomes `ServiceError::Api`, so a caller can map it to its own client response. The transport trait is intentionally narrow: attach the runtime's HTTP implementation there, with an explicit method and `Authorization: Bearer <value>` header.

The interface is plain REST, so the same storage pattern can sit beside a queue worker, a reminder sender, or a reporting command without another storage SDK.

## Scope

This repository demonstrates planning, request construction, envelope handling, and the business test. The `StorageTransport` seam is the adapter point for the HTTP runtime used by a deployed service.

## Setting up for real use: Nonprofit Multipart Media Rust

The example above is intentionally minimal. A few things to wire up for real use: The details below apply to Nonprofit Multipart Media Rust.

**Account & key**

**Nonprofit Multipart Media Rust:** Grab a key at the [Infrai console](https://infrai.cc) — one key and one bill across AI, email, storage and the rest, all plain REST. Billing & account docs: https://docs.infrai.cc.

**Nonprofit Multipart Media Rust: Storage**
- **Nonprofit Multipart Media Rust:** Create the bucket with the right ACL/region up front (`POST /v1/storage/bucket/create`); set CORS for browser uploads (`POST /v1/storage/bucket/set_cors`).
- **Nonprofit Multipart Media Rust:** Presigned URLs expire — set the shortest workable lifetime. Persistent objects bill by GB·month; set a TTL/lifecycle so unused blobs are reclaimed.
