BEGIN;
REVOKE ALL ON DATABASE k3cleaner FROM PUBLIC;
GRANT CONNECT ON DATABASE k3cleaner TO k3clean_app;
REVOKE ALL ON SCHEMA public FROM PUBLIC;
CREATE SCHEMA IF NOT EXISTS cleaner;
GRANT USAGE ON SCHEMA cleaner TO k3clean_app;
CREATE TABLE IF NOT EXISTS cleaner.scans (
 id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
 device_key text NOT NULL, captured_at timestamptz NOT NULL DEFAULT now(),
 model text NOT NULL, android text NOT NULL,
 packages integer NOT NULL, system_count integer NOT NULL, disabled integer NOT NULL,
 mem_kib bigint NOT NULL, available_kib bigint NOT NULL,
 selected_pss_kib bigint, selected_count integer NOT NULL,
 CHECK (mem_kib>0 AND available_kib BETWEEN 0 AND mem_kib)
);
CREATE INDEX IF NOT EXISTS scans_device_time ON cleaner.scans(device_key,captured_at DESC);
GRANT SELECT, INSERT ON cleaner.scans TO k3clean_app;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA cleaner TO k3clean_app;
COMMIT;
