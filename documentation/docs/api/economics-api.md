# Economics API

Use the payment gateway's HTTP address (default `http://localhost:8080`).
The gateway and node run separately. If they share a host, choose different ports.
Send POST bodies as JSON with `Content-Type: application/json`.
Only account usage requires an API key.

## `POST /api/v1/account/create`

No authentication header is required. Send `email` and `tier` as strings,
for example `{"email":"user@example.com","tier":"free"}`.
Only the `free` tier is accepted. A paid or unknown tier returns HTTP 400
and no account is created.
Save the returned `user_id` for payments and keep the `api_key` private.
The example masks the key.

```json
{
  "user_id": "b0f278f9-d1a8-4b67-b5cd-d4d7dd278578",
  "api_key": "strm_<redacted>",
  "tier": "free"
}
```

## `GET /api/v1/account/usage`

Send `x-api-key: <api_key>` using the key from account creation.
A missing or invalid key returns HTTP 401. The `total_spent` and `credits`
objects map token names to amounts and are empty for a new account.

```json
{
  "requests_this_month": 0,
  "total_spent": {},
  "credits": {},
  "tier": "free"
}
```

## `POST /api/v1/payment/add-credits`

No authentication header is required. Send the account's `user_id` (UUID),
a numeric `amount`, the `token` and exactly one payment proof.

- For Solana, supply the transaction signature in `tx_signature`.
- For Stripe, supply `payment_intent_id` and set `token` to `STRM`.

A missing proof or two proofs return HTTP 400. Reusing a consumed proof
returns HTTP 409. Check `success` even on HTTP 200 because verification
can return `false`. On success, `new_balance` is the balance for that token.

```json
{
  "success": true,
  "message": "Credits added successfully",
  "credits_added": 1.0,
  "new_balance": 1.0
}
```

## `GET /api/v1/pricing`

No authentication header is required. The gateway returns all pricing tiers
and its configured tokens. This example shows only the free tier.

```json
{
  "tiers": {
    "free": {
      "name": "Free",
      "requests_per_minute": 10,
      "requests_per_month": 1000,
      "cost_per_request_strm": 0.0,
      "cost_per_request_sol": 0.0,
      "features": ["Basic queries"]
    }
  },
  "supported_tokens": ["STRM", "SOL", "USDC"]
}
```

## `GET /api/v1/health`

No authentication header is required.

```json
{
  "status": "healthy",
  "service": "streamsync-gateway",
  "version": "0.1.0"
}
```

## Planned

The gateway does not currently implement these routes.

- Staking and unstaking — `GET /economics/stake/{wallet}`, `POST /economics/stake`, `POST /economics/unstake`
- Rewards — `GET /economics/rewards/pending`, `POST /economics/rewards/claim`, `GET /economics/rewards/history`
- Pricing — `GET /economics/pricing`, `POST /economics/pricing/calculate`
- Credits — `GET /economics/credits`, `POST /economics/credits`
