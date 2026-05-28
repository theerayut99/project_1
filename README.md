# Web App with Authentication

A secure web application built with Rust featuring user authentication and authorization.

## Features

- User registration and login
- JWT-based authentication
- Role-based authorization
- Secure password hashing
- RESTful API endpoints

## Prerequisites

- Rust 1.70 or higher
- Cargo (comes with Rust)
- PostgreSQL or SQLite (depending on configuration)

## Installation

1. Clone the repository:

```bash
git clone <repository-url>
cd project_1
```

2. Install dependencies:

```bash
cargo build --release
```

3. Set up environment variables:

Create a `.env` file in the project root:

```env
DATABASE_URL=postgresql://user:password@localhost/database
JWT_SECRET=your-secret-key
RUST_LOG=info
```

4. Run database migrations:

```bash
cargo run --bin migrate
```

## Usage

### Starting the Server

```bash
cargo run --release
```

The server will start on `http://localhost:8080` by default.

### API Endpoints

#### Authentication

- `POST /api/auth/register` - Register a new user
- `POST /api/auth/login` - Login and receive JWT token
- `POST /api/auth/logout` - Logout (invalidate token)
- `POST /api/auth/refresh` - Refresh JWT token

#### Protected Routes

- `GET /api/users/profile` - Get current user profile
- `PUT /api/users/profile` - Update user profile
- `GET /api/admin/users` - List all users (admin only)
- `DELETE /api/admin/users/{id}` - Delete user (admin only)

### Example Request

```bash
# Register a new user
curl -X POST http://localhost:8080/api/auth/register \
  -H "Content-Type: application/json" \
  -d '{"username":"john","email":"john@example.com","password":"secure123"}'

# Login
curl -X POST http://localhost:8080/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email":"john@example.com","password":"secure123"}'

# Access protected endpoint
curl -X GET http://localhost:8080/api/users/profile \
  -H "Authorization: Bearer <your-jwt-token>"
```

## Configuration

The application can be configured through environment variables or a `config.toml` file:

| Variable | Description | Default |
|----------|-------------|---------|
| `DATABASE_URL` | Database connection string | - |
| `JWT_SECRET` | Secret key for JWT signing | - |
| `RUST_LOG` | Log level | `info` |
| `SERVER_HOST` | Server host | `127.0.0.1` |
| `SERVER_PORT` | Server port | `8080` |
| `JWT_EXPIRATION` | JWT token expiration (hours) | `24` |

## Development

### Running Tests

```bash
cargo test
```

### Code Formatting

```bash
cargo fmt
```

### Linting

```bash
cargo clippy
```

## Project Structure

```
.
├── src/
│   ├── main.rs          # Application entry point
│   ├── auth.rs          # Authentication logic
│   ├── handlers.rs      # HTTP handlers
│   ├── models.rs        # Data models
│   └── routes.rs        # Route definitions
├── migrations/          # Database migrations
├── tests/               # Integration tests
└── README.md            # This file
```

## Contributing

Contributions are welcome! Please follow these guidelines:

1. **Fork** the repository
2. **Create a feature branch**: `git checkout -b feature/your-feature`
3. **Make your changes** following the existing code style
4. **Add tests** for new functionality
5. **Run tests**: `cargo test`
6. **Run linter**: `cargo clippy -- -D warnings`
7. **Format code**: `cargo fmt`
8. **Commit** your changes with clear messages
9. **Push** to your fork and submit a **Pull Request**

### Code Style

- Use `rustfmt` for consistent formatting
- Follow Rust naming conventions
- Write clear, documented code
- Add doc comments for public APIs
- Keep functions focused and small

### Commit Messages

Follow conventional commit format:

- `feat: add user registration`
- `fix: resolve token refresh issue`
- `docs: update API documentation`
- `refactor: improve auth module structure`

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Support

For issues and questions, please open an issue on GitHub.