DEFINE TABLE OVERWRITE trustee SCHEMAFULL;

DEFINE FIELD OVERWRITE name       ON trustee TYPE string ASSERT string::len(string::trim($value)) > 0;
DEFINE FIELD OVERWRITE phone      ON trustee TYPE option<string>;
DEFINE FIELD OVERWRITE note       ON trustee TYPE option<string>;

-- + they owe you, - you owe them
DEFINE FIELD OVERWRITE balance    ON trustee TYPE int DEFAULT 0;
DEFINE FIELD OVERWRITE archived   ON trustee TYPE bool DEFAULT false;
DEFINE FIELD OVERWRITE created_at ON trustee TYPE datetime DEFAULT time::now() READONLY;
DEFINE FIELD OVERWRITE updated_at ON trustee TYPE datetime VALUE time::now();

DEFINE INDEX OVERWRITE trustee_name ON TABLE trustee FIELDS name;
