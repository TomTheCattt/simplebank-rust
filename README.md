# SimpleBank - Rust Edition

A simple banking system built with Rust, Axum, and PostgreSQL.

## Features

- User authentication (register, login, JWT)
- Account management (create, list, get)
- Money transfers between accounts
- Transaction history (entries)
- RESTful API with OpenAPI documentation
- Database migrations with sqlx
- Observability (tracing, structured logging)

## Tech Stack

- **Language**: Rust 2021 Edition
- **Web Framework**: Axum
- **Database**: PostgreSQL with sqlx
- **Async Runtime**: Tokio
- **Serialization**: Serde
- **Validation**: Validator
- **Configuration**: Config + dotenvy
- **Observability**: Tracing + tracing-subscriber
- **Password Hashing**: Argon2

## Project Structure

```
simplebank-rust/
├── Cargo.toml
├── Cargo.lock
├── .env.example
├── .gitignore
├── docker-compose.yml
├── README.md
│
├── migrations/           # SQL migrations
│
├── src/
│   ├── main.rs          # Entry point
│   ├── lib.rs           # Library root
│   │
│   ├── modules/         # Business logic modules
│   │   ├── user/        # User management
│   │   ├── account/     # Account management
│   │   ├── transfer/    # Money transfers
│   │   └── entry/       # Transaction entries
│   │
│   └── shared/          # Shared utilities
│       ├── config/      # Configuration
│       ├── database/    # Database connection
│       └── observability/ # Logging & tracing
│
├── tests/               # Integration tests
│
└── .github/
    └── workflows/
        └── ci.yml       # CI/CD pipeline
```

## Getting Started

### Prerequisites

- Rust 1.75+
- PostgreSQL 16+
- Docker & Docker Compose (optional)

### Local Development

1. Clone the repository
2. Copy `.env.example` to `.env` and configure
3. Start dependencies:
   ```bash
   docker-compose up -d postgres redis
   ```
4. Run migrations:
   ```bash
   cargo install sqlx-cli
   sqlx migrate run
   ```
5. Run the server:
   ```bash
   cargo run
   ```

### With Docker

```bash
docker-compose up --build
```

The API will be available at `http://localhost:8080`.

## API Endpoints

### Authentication
- `POST /api/v1/auth/register` - Register new user
- `POST /api/v1/auth/login` - Login user

### Users
- `GET /api/v1/users/me` - Get current user profile
- `PATCH /api/v1/users/me` - Update profile

### Accounts
- `POST /api/v1/accounts` - Create account
- `GET /api/v1/accounts` - List accounts
- `GET /api/v1/accounts/:id` - Get account
- `PATCH /api/v1/accounts/:id` - Update account

### Transfers
- `POST /api/v1/transfers` - Create transfer
- `GET /api/v1/transfers` - List transfers
- `GET /api/v1/transfers/:id` - Get transfer

### Entries
- `GET /api/v1/entries` - List entries
- `GET /api/v1/entries/:id` - Get entry

## Testing

```bash
# Run all tests
cargo test

# Run integration tests
cargo test --test integration
```

## License

MIT
