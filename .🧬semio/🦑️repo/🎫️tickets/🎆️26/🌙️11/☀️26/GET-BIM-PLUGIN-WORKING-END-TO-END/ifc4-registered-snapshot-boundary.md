# IFC4 registered snapshot boundary

The installed IFC4 ArtifactSqliteSnapshot implementation calls reconstruction::read from its synchronous from_sqlite_database method. The framework trait takes a database and SqliteSnapshotControl and returns the complete Self. The workspace-receiving reconstruct wrapper executes that method inside one allocation closure; it does not supply a retained StepContext or preserve the staged paid cursor across calls.

The registered IfcSnapshot owns PagedList<IfcEntity>, while each IfcEntity owns Vec<IfcValue> arguments and Vec<IfcComplexType>. The staged certified SQL output owns paged argument and component rows plus an index. Replacing the field requires coordinated model, schema, serialization, mutation, diff and native decoding changes; flattening would violate the paid allocation boundary for large rows. A resumable framework reconstruction contract is also required.

Private compatibility-preserving model view successor 74c8d6498ae314e3b55bd598c52dce8706d0124d0026a3fe36f9ba9426d6bf58 adds a paid borrow of an existing IfcSnapshot entity through the common view. Its installed-receiver fixture successor b873cfa78520da96b3f2b64508eec39a6b04f645b4c5e2be61fdd1cfcff2e7a5 is rustfmt checked only and has not run. No registered decoder or live source was changed.
