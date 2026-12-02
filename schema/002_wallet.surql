DEFINE TABLE OVERWRITE wallet SCHEMAFULL;

DEFINE FIELD OVERWRITE name       ON wallet TYPE string ASSERT string::len(string::trim($value)) > 0;
DEFINE FIELD OVERWRITE kind       ON wallet TYPE string ASSERT $value IN ['cash', 'bank', 'mobile_wallet', 'load'];
DEFINE FIELD OVERWRITE note       ON wallet TYPE option<string>;
DEFINE FIELD OVERWRITE sort_order ON wallet TYPE int DEFAULT 0;
DEFINE FIELD OVERWRITE archived   ON wallet TYPE bool DEFAULT false;
DEFINE FIELD OVERWRITE created_at ON wallet TYPE datetime DEFAULT time::now() READONLY;

DEFINE INDEX OVERWRITE unique_wallet_name ON TABLE wallet FIELDS name UNIQUE;
