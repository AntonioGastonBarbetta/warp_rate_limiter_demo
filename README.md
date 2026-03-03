# 🚀 Warp Rate Limiter Demo — Sliding Window Rate Limiting in Rust

![Rust](https://img.shields.io/badge/Rust-2021%20Edition-orange?logo=rust)
![Warp](https://img.shields.io/badge/Warp-Web%20Framework-blue)
![Tokio](https://img.shields.io/badge/Tokio-Async%20Runtime-blue)

---

## 📌 Overview

This project implements a production-style in-memory rate limiter using
Warp, Tokio, and Serde.
It applies a sliding-window algorithm to limit incoming HTTP requests
per client IP address, returning structured JSON responses based on
rate limit evaluation.

The example focuses on concurrency-safe shared state, background cleanup,
and production-oriented API behavior.

---

## 🎯 Rate Limiting Rules

- Maximum 5 requests per 10-second sliding window per client IP
- Exceeding the limit returns HTTP 429 with:
  { "error": "too many requests" }
- Allowed requests return HTTP 200 with:
  { "status": "ok" }

---

## 📁 Project Structure

warp_rate_limiter_demo/
├── Cargo.toml
├── .gitignore
├── README.md
└── src/
    ├── main.rs
    └── rate_limiter.rs

---

## 🧠 Concepts Demonstrated

- Sliding-window rate limiting
- Shared mutable state with concurrency control
- IP-based request tracking
- Background cleanup task to prevent memory growth
- HTTP 429 handling with structured JSON responses
- Async request handling with Tokio
- Clean filter composition in Warp

---

## ▶️ Running the Project

cargo run

The server listens on:

127.0.0.1:3030

---

## 🧪 Testing with curl

Successful request:

curl -i http://127.0.0.1:3030/

Expected response (HTTP 200):

{ "status": "ok" }

---

Trigger rate limiting (run 6 times rapidly):

for i in $(seq 1 6); do curl -s -o /dev/null -w "%{http_code}\n" http://127.0.0.1:3030/; done

Expected output:

200
200
200
200
200
429

---

Inspect the 429 body:

curl -i http://127.0.0.1:3030/

Expected response after limit exhaustion (HTTP 429):

{ "error": "too many requests" }

---

Windows (PowerShell):

1..6 | ForEach-Object { (Invoke-WebRequest -Uri http://127.0.0.1:3030/ -UseBasicParsing).StatusCode }

---

## 🙋‍♂️ About Me

I'm a full stack developer from Argentina, with solid experience in Rust,
asynchronous programming, and backend-oriented systems.
I publish small, focused Rust projects like this one to demonstrate concrete
backend patterns, runtime behavior, and clean Rust design.

---

## 🤝 Let’s Connect

GitHub: https://github.com/AntonioGastonBarbetta/  
LinkedIn: https://www.linkedin.com/in/agbarbetta/  
Email: a.g.barbetta@gmail.com

---

## 📎 Code Summary

This program starts an asynchronous HTTP server using Warp on top of the
Tokio runtime.
A sliding-window rate limiter tracks request timestamps per client IP
using a concurrency-safe in-memory structure.
Each incoming request first evicts stale timestamps before evaluating
whether the request exceeds the allowed threshold.
When the limit is reached, the server responds with HTTP 429 and a
structured JSON error.
A background cleanup task periodically removes inactive IP entries
to prevent unbounded memory growth.
The rate limiter is internally shared using Arc, allowing safe and
efficient cloning across Warp filters.