DEFINE TABLE OVERWRITE user SCHEMAFULL;

DEFINE FIELD OVERWRITE name          ON user TYPE string ASSERT string::len(string::trim($value)) > 0;
DEFINE FIELD OVERWRITE email         ON user TYPE string
    VALUE string::lowercase(string::trim($value))
    ASSERT string::is::email($value);
DEFINE FIELD OVERWRITE password_hash ON user TYPE string;
DEFINE FIELD OVERWRITE verified      ON user TYPE bool DEFAULT false;
DEFINE FIELD OVERWRITE created_at    ON user TYPE datetime DEFAULT time::now() READONLY;
DEFINE FIELD OVERWRITE updated_at    ON user TYPE datetime VALUE time::now();

DEFINE INDEX OVERWRITE unique_email ON TABLE user FIELDS email UNIQUE;
