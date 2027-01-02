-- Names and descriptions live in the typed `*_translations` tables since
-- 20260712000000. The legacy columns are no longer written, so they must accept
-- NULL for new entities to be created.
ALTER TABLE categories ALTER COLUMN name DROP NOT NULL;
ALTER TABLE categories ALTER COLUMN description DROP NOT NULL;
ALTER TABLE product_types ALTER COLUMN name DROP NOT NULL;
ALTER TABLE product_types ALTER COLUMN description DROP NOT NULL;
ALTER TABLE products ALTER COLUMN name DROP NOT NULL;
ALTER TABLE products ALTER COLUMN description DROP NOT NULL;
