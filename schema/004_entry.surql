DEFINE TABLE OVERWRITE entry SCHEMAFULL;

DEFINE FIELD OVERWRITE trustee   ON entry TYPE record<trustee>;
DEFINE FIELD OVERWRITE amount    ON entry TYPE int ASSERT $value > 0;
-- 'in' = money came to us (green), 'out' = money went from us (red)
DEFINE FIELD OVERWRITE direction ON entry TYPE string ASSERT $value IN ['in', 'out'];
DEFINE FIELD OVERWRITE at        ON entry TYPE datetime DEFAULT time::now();
DEFINE FIELD OVERWRITE note      ON entry TYPE option<string>;
DEFINE FIELD OVERWRITE voided    ON entry TYPE bool DEFAULT false;

DEFINE INDEX OVERWRITE entry_trustee ON TABLE entry FIELDS trustee, at;
