BEGIN;
CREATE TABLE IF NOT EXISTS cleaner.essentials (
 device_key text NOT NULL,
 package_id text NOT NULL,
 suggested boolean NOT NULL DEFAULT false,
 PRIMARY KEY (device_key, package_id)
);
GRANT SELECT, INSERT, DELETE, UPDATE (suggested) ON cleaner.essentials TO k3clean_app;
CREATE TABLE IF NOT EXISTS cleaner.disturbances (
 device_key text NOT NULL,
 day date NOT NULL DEFAULT current_date,
 location text NOT NULL CHECK (location IN ('notification','lock','browser','inside','unknown')),
 confirmed boolean NOT NULL
);
GRANT SELECT, INSERT ON cleaner.disturbances TO k3clean_app;
COMMIT;
