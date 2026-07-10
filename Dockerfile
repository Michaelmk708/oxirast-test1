# Stage 1: Build the Oxirast static assets
FROM rust:1.75-slim-bookworm as builder

# Install system dependencies needed for Tailwind and WebAssembly bindings
RUN apt-get update && apt-get install -y pkg-config libssl-dev npm curl && rm -rf /var/lib/apt/lists/*

# Install the WebAssembly target toolchain
RUN rustup target add wasm32-unknown-unknown

# Force-install your custom framework CLI tool globally inside the container
RUN cargo install oxirast-cli --version 1.0.3

WORKDIR /app
COPY . .

# Install Tailwind natively inside the container environment
RUN npm install -D tailwindcss

# Execute your production build to populate the /dist folder
RUN oxirast-cli build

# Stage 2: Serve the compiled /dist folder via Nginx
FROM nginx:alpine

# Copy the static production folder into Nginx's public server directory
COPY --from=builder /app/dist /usr/share/nginx/html

# Expose port 80 for global web traffic
EXPOSE 80

CMD ["nginx", "-g", "daemon off;"]