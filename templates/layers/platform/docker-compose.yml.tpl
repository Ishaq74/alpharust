@@meta when=docker@@
# Démarrage : `docker compose up --build` puis http://localhost:4321
services:
  web:
    build: .
    ports:
      - "4321:4321"
    env_file:
      - .env
    environment:
      DB_ENV: PROD
@@if postgres@@
      DATABASE_URL_PROD: postgresql://postgres:${POSTGRES_PASSWORD:-postgres}@db:5432/@@db_name@@
@@else@@
@@if mysql@@
      DATABASE_URL_PROD: mysql://root:${MYSQL_ROOT_PASSWORD:-root}@db:3306/@@db_name@@
@@else@@
@@if libsql@@
      DATABASE_URL_PROD: file:/data/@@db_name@@.prod.db
@@else@@
      DATABASE_URL_PROD: /data/@@db_name@@.prod.db
@@end@@
@@end@@
@@end@@
@@if auth@@
      BETTER_AUTH_URL: http://localhost:4321
@@end@@
@@if sqlite|libsql@@
    volumes:
      - app-data:/data
@@end@@
@@if postgres|mysql@@
    depends_on:
      db:
        condition: service_healthy
@@end@@
@@if postgres@@

  db:
    image: postgres:17-alpine
    environment:
      POSTGRES_PASSWORD: ${POSTGRES_PASSWORD:-postgres}
      POSTGRES_DB: @@db_name@@
    volumes:
      - pg-data:/var/lib/postgresql/data
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U postgres"]
      interval: 5s
      timeout: 5s
      retries: 10
@@end@@
@@if mysql@@

  db:
    image: mysql:8.4
    environment:
      MYSQL_ROOT_PASSWORD: ${MYSQL_ROOT_PASSWORD:-root}
      MYSQL_DATABASE: @@db_name@@
    volumes:
      - mysql-data:/var/lib/mysql
    healthcheck:
      test: ["CMD", "mysqladmin", "ping", "-h", "127.0.0.1", "-proot"]
      interval: 5s
      timeout: 5s
      retries: 20
@@end@@
@@if sqlite|libsql|postgres|mysql@@

volumes:
@@if sqlite|libsql@@
  app-data:
@@end@@
@@if postgres@@
  pg-data:
@@end@@
@@if mysql@@
  mysql-data:
@@end@@
@@end@@
