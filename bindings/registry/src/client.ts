import {RepoInfo, ContractEvent} from './types.js';
import {Spec, AssembledTransaction, Client as ContractClient, ClientOptions as ContractClientOptions, MethodOptions, ExternalExecutableRef} from '@stellar/stellar-sdk/contract';
import {Address, xdr} from '@stellar/stellar-sdk';

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export interface Client {
  admin(options?: MethodOptions): Promise<AssembledTransaction<string>>;
  /**
   * In-place upgrade (used by `ctg upgrade`). Admin only.
   */
  upgrade(args: { new_wasm_hash: Uint8Array }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  get_repo(args: { repo: string }, options?: MethodOptions): Promise<AssembledTransaction<RepoInfo | null>>;
  /**
   * Register a GitMoon repository slug to `maintainer`. The maintainer signs.
   */
  register(args: { repo: string; maintainer: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  maintainer(args: { repo: string }, options?: MethodOptions): Promise<AssembledTransaction<string>>;
  repo_count(options?: MethodOptions): Promise<AssembledTransaction<number>>;
  is_maintainer(args: { repo: string; who: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<boolean>>;
  is_registered(args: { repo: string }, options?: MethodOptions): Promise<AssembledTransaction<boolean>>;
  /**
   * Cross-contract permission check used by `releases` and `rewards`.
   *
   * Panics unless `caller` is the repo's maintainer AND `caller` authorized
   * this invocation. Dependent contracts call `caller.require_auth()` first,
   * so the signed authorization tree is `dependent.fn -> registry.assert_maintainer`;
   * a signature for one repo or one call cannot be replayed for another.
   * The function has no side effects, so a stand-alone signature for it
   * grants nothing.
   */
  assert_maintainer(args: { repo: string; caller: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  /**
   * Hand the repository to a new maintainer. Both the current and the new
   * maintainer sign, so a repo can never be pushed onto a wrong address.
   */
  transfer_maintainer(args: { repo: string; new_maintainer: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
}

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export class Client extends ContractClient {
  constructor(public readonly options: ContractClientOptions) {
    super(
      new Spec(["AAAAAQAAAAAAAAAAAAAACFJlcG9JbmZvAAAAAwAAAAAAAAAKbWFpbnRhaW5lcgAAAAAAEwAAAAAAAAANcmVnaXN0ZXJlZF9hdAAAAAAAAAQAAAAAAAAACnVwZGF0ZWRfYXQAAAAAAAQ=", "AAAABAAAAAAAAAAAAAAADVJlZ2lzdHJ5RXJyb3IAAAAAAAAFAAAAAAAAABFBbHJlYWR5UmVnaXN0ZXJlZAAAAAAAAAEAAAAAAAAADU5vdFJlZ2lzdGVyZWQAAAAAAAACAAAAAAAAAA1Ob3RNYWludGFpbmVyAAAAAAAAAwAAAAAAAAALSW52YWxpZFNsdWcAAAAABAAAAAAAAAAOU2FtZU1haW50YWluZXIAAAAAAAU=", "AAAABQAAAAAAAAAAAAAADlJlcG9SZWdpc3RlcmVkAAAAAAABAAAAD3JlcG9fcmVnaXN0ZXJlZAAAAAACAAAAAAAAAARyZXBvAAAAEAAAAAEAAAAAAAAACm1haW50YWluZXIAAAAAABMAAAAAAAAAAg==", "AAAABQAAAAAAAAAAAAAAFU1haW50YWluZXJUcmFuc2ZlcnJlZAAAAAAAAAEAAAAWbWFpbnRhaW5lcl90cmFuc2ZlcnJlZAAAAAAAAwAAAAAAAAAEcmVwbwAAABAAAAABAAAAAAAAAARmcm9tAAAAEwAAAAAAAAAAAAAAAnRvAAAAAAATAAAAAAAAAAI=", "AAAAAAAAAAAAAAAFYWRtaW4AAAAAAAAAAAAAAQAAABM=", "AAAAAAAAADVJbi1wbGFjZSB1cGdyYWRlICh1c2VkIGJ5IGBjdGcgdXBncmFkZWApLiBBZG1pbiBvbmx5LgAAAAAAAAd1cGdyYWRlAAAAAAEAAAAAAAAADW5ld193YXNtX2hhc2gAAAAAAAPuAAAAIAAAAAA=", "AAAAAAAAAAAAAAAIZ2V0X3JlcG8AAAABAAAAAAAAAARyZXBvAAAAEAAAAAEAAAPoAAAH0AAAAAhSZXBvSW5mbw==", "AAAAAAAAAElSZWdpc3RlciBhIEdpdE1vb24gcmVwb3NpdG9yeSBzbHVnIHRvIGBtYWludGFpbmVyYC4gVGhlIG1haW50YWluZXIgc2lnbnMuAAAAAAAACHJlZ2lzdGVyAAAAAgAAAAAAAAAEcmVwbwAAABAAAAAAAAAACm1haW50YWluZXIAAAAAABMAAAAA", "AAAAAAAAAAAAAAAKbWFpbnRhaW5lcgAAAAAAAQAAAAAAAAAEcmVwbwAAABAAAAABAAAAEw==", "AAAAAAAAAAAAAAAKcmVwb19jb3VudAAAAAAAAAAAAAEAAAAE", "AAAAAAAAAE5gYWRtaW5gIG1heSBvbmx5IHVwZ3JhZGUgdGhlIGNvbnRyYWN0IGNvZGUuIEl0IGhhcyBubyBwb3dlciBvdmVyIHJlcG9zaXRvcmllcy4AAAAAAA1fX2NvbnN0cnVjdG9yAAAAAAAAAQAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAA==", "AAAAAAAAAAAAAAANaXNfbWFpbnRhaW5lcgAAAAAAAAIAAAAAAAAABHJlcG8AAAAQAAAAAAAAAAN3aG8AAAAAEwAAAAEAAAAB", "AAAAAAAAAAAAAAANaXNfcmVnaXN0ZXJlZAAAAAAAAAEAAAAAAAAABHJlcG8AAAAQAAAAAQAAAAE=", "AAAAAAAAAb5Dcm9zcy1jb250cmFjdCBwZXJtaXNzaW9uIGNoZWNrIHVzZWQgYnkgYHJlbGVhc2VzYCBhbmQgYHJld2FyZHNgLgoKUGFuaWNzIHVubGVzcyBgY2FsbGVyYCBpcyB0aGUgcmVwbydzIG1haW50YWluZXIgQU5EIGBjYWxsZXJgIGF1dGhvcml6ZWQKdGhpcyBpbnZvY2F0aW9uLiBEZXBlbmRlbnQgY29udHJhY3RzIGNhbGwgYGNhbGxlci5yZXF1aXJlX2F1dGgoKWAgZmlyc3QsCnNvIHRoZSBzaWduZWQgYXV0aG9yaXphdGlvbiB0cmVlIGlzIGBkZXBlbmRlbnQuZm4gLT4gcmVnaXN0cnkuYXNzZXJ0X21haW50YWluZXJgOwphIHNpZ25hdHVyZSBmb3Igb25lIHJlcG8gb3Igb25lIGNhbGwgY2Fubm90IGJlIHJlcGxheWVkIGZvciBhbm90aGVyLgpUaGUgZnVuY3Rpb24gaGFzIG5vIHNpZGUgZWZmZWN0cywgc28gYSBzdGFuZC1hbG9uZSBzaWduYXR1cmUgZm9yIGl0CmdyYW50cyBub3RoaW5nLgAAAAAAEWFzc2VydF9tYWludGFpbmVyAAAAAAAAAgAAAAAAAAAEcmVwbwAAABAAAAAAAAAABmNhbGxlcgAAAAAAEwAAAAA=", "AAAAAAAAAIpIYW5kIHRoZSByZXBvc2l0b3J5IHRvIGEgbmV3IG1haW50YWluZXIuIEJvdGggdGhlIGN1cnJlbnQgYW5kIHRoZSBuZXcKbWFpbnRhaW5lciBzaWduLCBzbyBhIHJlcG8gY2FuIG5ldmVyIGJlIHB1c2hlZCBvbnRvIGEgd3JvbmcgYWRkcmVzcy4AAAAAABN0cmFuc2Zlcl9tYWludGFpbmVyAAAAAAIAAAAAAAAABHJlcG8AAAAQAAAAAAAAAA5uZXdfbWFpbnRhaW5lcgAAAAAAEwAAAAA="]),
      options
    );
  }

   static deploy<T = Client>(args: { admin: string | Address }, options: MethodOptions & Omit<ContractClientOptions, 'contractId'> & { salt?: Uint8Array; address?: string; } & ({ wasmHash: Uint8Array | string; format?: "hex" | "base64"; externalRef?: never; } | { externalRef: ExternalExecutableRef; wasmHash?: never; format?: never; })): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy(args, options);
  }
  public readonly fromJson = {
    admin : this.txFromJson<string>,  upgrade : this.txFromJson<void>,  get_repo : this.txFromJson<RepoInfo | null>,  register : this.txFromJson<void>,  maintainer : this.txFromJson<string>,  repo_count : this.txFromJson<number>,  is_maintainer : this.txFromJson<boolean>,  is_registered : this.txFromJson<boolean>,  assert_maintainer : this.txFromJson<void>,  transfer_maintainer : this.txFromJson<void>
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
   * Build a topics filter row for the "RepoRegistered" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  repoRegisteredEventFilter(topicValues?: { repo?: string }): string[] {
    return this.spec.eventTopicFilter("RepoRegistered", topicValues);
  }
  /**
   * Build a topics filter row for the "MaintainerTransferred" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  maintainerTransferredEventFilter(topicValues?: { repo?: string }): string[] {
    return this.spec.eventTopicFilter("MaintainerTransferred", topicValues);
  }
}