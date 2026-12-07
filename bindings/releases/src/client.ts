import {Release, ContractEvent} from './types.js';
import {Spec, AssembledTransaction, Client as ContractClient, ClientOptions as ContractClientOptions, MethodOptions, ExternalExecutableRef} from '@stellar/stellar-sdk/contract';
import {Address, xdr} from '@stellar/stellar-sdk';

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export interface Client {
  latest(args: { repo: string }, options?: MethodOptions): Promise<AssembledTransaction<Release | null>>;
  /**
   * True when `hash` matches the published hash for `repo@version`.
   */
  verify(args: { repo: string; version: string; hash: Uint8Array }, options?: MethodOptions): Promise<AssembledTransaction<boolean>>;
  /**
   * Publish an immutable release. Versions cannot be overwritten.
   */
  publish(args: { caller: string | Address; repo: string; version: string; hash: Uint8Array }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  upgrade(args: { new_wasm_hash: Uint8Array }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  registry(options?: MethodOptions): Promise<AssembledTransaction<string>>;
  versions(args: { repo: string }, options?: MethodOptions): Promise<AssembledTransaction<Array<string>>>;
  get_release(args: { repo: string; version: string }, options?: MethodOptions): Promise<AssembledTransaction<Release | null>>;
  is_published(args: { repo: string; version: string }, options?: MethodOptions): Promise<AssembledTransaction<boolean>>;
}

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export class Client extends ContractClient {
  constructor(public readonly options: ContractClientOptions) {
    super(
      new Spec(["AAAAAQAAAAAAAAAAAAAAB1JlbGVhc2UAAAAABQAAAAAAAAAEaGFzaAAAA+4AAAAgAAAAAAAAAAZsZWRnZXIAAAAAAAQAAAAAAAAACXB1Ymxpc2hlcgAAAAAAABMAAAAAAAAACXRpbWVzdGFtcAAAAAAAAAYAAAAAAAAAB3ZlcnNpb24AAAAAEA==", "AAAABAAAAAAAAAAAAAAADVJlbGVhc2VzRXJyb3IAAAAAAAAEAAAAAAAAAA1WZXJzaW9uRXhpc3RzAAAAAAAAAQAAAAAAAAAITm90Rm91bmQAAAACAAAAAAAAAA5JbnZhbGlkVmVyc2lvbgAAAAAAAwAAAAAAAAAPVG9vTWFueVJlbGVhc2VzAAAAAAQ=", "AAAABQAAAAAAAAAAAAAAEFJlbGVhc2VQdWJsaXNoZWQAAAABAAAAEXJlbGVhc2VfcHVibGlzaGVkAAAAAAAABAAAAAAAAAAEcmVwbwAAABAAAAABAAAAAAAAAAd2ZXJzaW9uAAAAABAAAAAAAAAAAAAAAARoYXNoAAAD7gAAACAAAAAAAAAAAAAAAAlwdWJsaXNoZXIAAAAAAAATAAAAAAAAAAI=", "AAAAAAAAAAAAAAAGbGF0ZXN0AAAAAAABAAAAAAAAAARyZXBvAAAAEAAAAAEAAAPoAAAH0AAAAAdSZWxlYXNlAA==", "AAAAAAAAAD9UcnVlIHdoZW4gYGhhc2hgIG1hdGNoZXMgdGhlIHB1Ymxpc2hlZCBoYXNoIGZvciBgcmVwb0B2ZXJzaW9uYC4AAAAABnZlcmlmeQAAAAAAAwAAAAAAAAAEcmVwbwAAABAAAAAAAAAAB3ZlcnNpb24AAAAAEAAAAAAAAAAEaGFzaAAAA+4AAAAgAAAAAQAAAAE=", "AAAAAAAAAD1QdWJsaXNoIGFuIGltbXV0YWJsZSByZWxlYXNlLiBWZXJzaW9ucyBjYW5ub3QgYmUgb3ZlcndyaXR0ZW4uAAAAAAAAB3B1Ymxpc2gAAAAABAAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAAAAAARyZXBvAAAAEAAAAAAAAAAHdmVyc2lvbgAAAAAQAAAAAAAAAARoYXNoAAAD7gAAACAAAAAA", "AAAAAAAAAAAAAAAHdXBncmFkZQAAAAABAAAAAAAAAA1uZXdfd2FzbV9oYXNoAAAAAAAD7gAAACAAAAAA", "AAAAAAAAAAAAAAAIcmVnaXN0cnkAAAAAAAAAAQAAABM=", "AAAAAAAAAAAAAAAIdmVyc2lvbnMAAAABAAAAAAAAAARyZXBvAAAAEAAAAAEAAAPqAAAAEA==", "AAAAAAAAAAAAAAALZ2V0X3JlbGVhc2UAAAAAAgAAAAAAAAAEcmVwbwAAABAAAAAAAAAAB3ZlcnNpb24AAAAAEAAAAAEAAAPoAAAH0AAAAAdSZWxlYXNlAA==", "AAAAAAAAAAAAAAAMaXNfcHVibGlzaGVkAAAAAgAAAAAAAAAEcmVwbwAAABAAAAAAAAAAB3ZlcnNpb24AAAAAEAAAAAEAAAAB", "AAAAAAAAAExXaXJlZCBieSBDYWF0aW5nYTogYHJlZ2lzdHJ5YCBjb21lcyBmcm9tIGAke2NvbnRyYWN0cy5yZWdpc3RyeS5jb250cmFjdElkfWAuAAAADV9fY29uc3RydWN0b3IAAAAAAAACAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAACHJlZ2lzdHJ5AAAAEwAAAAA="]),
      options
    );
  }

   static deploy<T = Client>(args: { admin: string | Address; registry: string | Address }, options: MethodOptions & Omit<ContractClientOptions, 'contractId'> & { salt?: Uint8Array; address?: string; } & ({ wasmHash: Uint8Array | string; format?: "hex" | "base64"; externalRef?: never; } | { externalRef: ExternalExecutableRef; wasmHash?: never; format?: never; })): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy(args, options);
  }
  public readonly fromJson = {
    latest : this.txFromJson<Release | null>,  verify : this.txFromJson<boolean>,  publish : this.txFromJson<void>,  upgrade : this.txFromJson<void>,  registry : this.txFromJson<string>,  versions : this.txFromJson<Array<string>>,  get_release : this.txFromJson<Release | null>,  is_published : this.txFromJson<boolean>
  };

  /** @deprecated Use fromJson instead. */
  public readonly fromJSON = this.fromJson;

  /**
   * Parse a raw contract event (topics + data) into a typed {@link ContractEvent}.
   */
  parseEvent(topics: xdr.ScVal[] | string[], data: xdr.ScVal | string): ContractEvent | undefined {
    return this.spec.parseEvent(topics, data) as ContractEvent | undefined;
  }
  /**
   * Build a topics filter row for the "ReleasePublished" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  releasePublishedEventFilter(topicValues?: { repo?: string }): string[] {
    return this.spec.eventTopicFilter("ReleasePublished", topicValues);
  }
}