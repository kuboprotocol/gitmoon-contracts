import {ContractEvent} from './types.js';
import {Spec, AssembledTransaction, Client as ContractClient, ClientOptions as ContractClientOptions, MethodOptions, ExternalExecutableRef} from '@stellar/stellar-sdk/contract';
import {Address, xdr} from '@stellar/stellar-sdk';

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export interface Client {
  /**
   * Maintainer pays `contributor` from the repo pool for work shipped in `version`.
   */
  pay(args: { maintainer: string | Address; repo: string; contributor: string | Address; amount: bigint; version: string }, options?: MethodOptions): Promise<AssembledTransaction<bigint>>;
  /**
   * Move `amount` of the reward token from `from` into the repo's pool.
   */
  fund(args: { from: string | Address; repo: string; amount: bigint }, options?: MethodOptions): Promise<AssembledTransaction<bigint>>;
  token(options?: MethodOptions): Promise<AssembledTransaction<string>>;
  earned(args: { contributor: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<bigint>>;
  balance(args: { repo: string }, options?: MethodOptions): Promise<AssembledTransaction<bigint>>;
  upgrade(args: { new_wasm_hash: Uint8Array }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  registry(options?: MethodOptions): Promise<AssembledTransaction<string>>;
  releases(options?: MethodOptions): Promise<AssembledTransaction<string>>;
  total_paid(args: { repo: string }, options?: MethodOptions): Promise<AssembledTransaction<bigint>>;
}

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export class Client extends ContractClient {
  constructor(public readonly options: ContractClientOptions) {
    super(
      new Spec(["AAAABQAAAAAAAAAAAAAAClJlcG9GdW5kZWQAAAAAAAEAAAALcmVwb19mdW5kZWQAAAAABAAAAAAAAAAEcmVwbwAAABAAAAABAAAAAAAAAARmcm9tAAAAEwAAAAAAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAAAAAAB2JhbGFuY2UAAAAACwAAAAAAAAAC", "AAAABAAAAAAAAAAAAAAADFJld2FyZHNFcnJvcgAAAAYAAAAAAAAADUludmFsaWRBbW91bnQAAAAAAAABAAAAAAAAABFSZXBvTm90UmVnaXN0ZXJlZAAAAAAAAAIAAAAAAAAAE0luc3VmZmljaWVudEJhbGFuY2UAAAAAAwAAAAAAAAATUmVsZWFzZU5vdFB1Ymxpc2hlZAAAAAAEAAAAAAAAAApSZWVudHJhbmN5AAAAAAAFAAAAAAAAAAtTZWxmUGF5bWVudAAAAAAG", "AAAABQAAAAAAAAAAAAAAD0NvbnRyaWJ1dG9yUGFpZAAAAAABAAAAEGNvbnRyaWJ1dG9yX3BhaWQAAAAGAAAAAAAAAARyZXBvAAAAEAAAAAEAAAAAAAAAC2NvbnRyaWJ1dG9yAAAAABMAAAABAAAAAAAAAAptYWludGFpbmVyAAAAAAATAAAAAAAAAAAAAAAHdmVyc2lvbgAAAAAQAAAAAAAAAAAAAAAGYW1vdW50AAAAAAALAAAAAAAAAAAAAAAHYmFsYW5jZQAAAAALAAAAAAAAAAI=", "AAAAAAAAAE9NYWludGFpbmVyIHBheXMgYGNvbnRyaWJ1dG9yYCBmcm9tIHRoZSByZXBvIHBvb2wgZm9yIHdvcmsgc2hpcHBlZCBpbiBgdmVyc2lvbmAuAAAAAANwYXkAAAAABQAAAAAAAAAKbWFpbnRhaW5lcgAAAAAAEwAAAAAAAAAEcmVwbwAAABAAAAAAAAAAC2NvbnRyaWJ1dG9yAAAAABMAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAHdmVyc2lvbgAAAAAQAAAAAQAAAAs=", "AAAAAAAAAENNb3ZlIGBhbW91bnRgIG9mIHRoZSByZXdhcmQgdG9rZW4gZnJvbSBgZnJvbWAgaW50byB0aGUgcmVwbydzIHBvb2wuAAAAAARmdW5kAAAAAwAAAAAAAAAEZnJvbQAAABMAAAAAAAAABHJlcG8AAAAQAAAAAAAAAAZhbW91bnQAAAAAAAsAAAABAAAACw==", "AAAAAAAAAAAAAAAFdG9rZW4AAAAAAAAAAAAAAQAAABM=", "AAAAAAAAAAAAAAAGZWFybmVkAAAAAAABAAAAAAAAAAtjb250cmlidXRvcgAAAAATAAAAAQAAAAs=", "AAAAAAAAAAAAAAAHYmFsYW5jZQAAAAABAAAAAAAAAARyZXBvAAAAEAAAAAEAAAAL", "AAAAAAAAAAAAAAAHdXBncmFkZQAAAAABAAAAAAAAAA1uZXdfd2FzbV9oYXNoAAAAAAAD7gAAACAAAAAA", "AAAAAAAAAAAAAAAIcmVnaXN0cnkAAAAAAAAAAQAAABM=", "AAAAAAAAAAAAAAAIcmVsZWFzZXMAAAAAAAAAAQAAABM=", "AAAAAAAAAAAAAAAKdG90YWxfcGFpZAAAAAAAAQAAAAAAAAAEcmVwbwAAABAAAAABAAAACw==", "AAAAAAAAAHVXaXJlZCBieSBDYWF0aW5nYSBmcm9tIGBjYWF0aW5nYS5hcnRpZmFjdHMuanNvbmA6CmByZWdpc3RyeWAgLyBgcmVsZWFzZXNgID0gc2libGluZyBjb250cmFjdCBJRHMsIGB0b2tlbmAgPSBVU0RDIFNBQy4AAAAAAAANX19jb25zdHJ1Y3RvcgAAAAAAAAQAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAIcmVnaXN0cnkAAAATAAAAAAAAAAhyZWxlYXNlcwAAABMAAAAAAAAABXRva2VuAAAAAAAAEwAAAAA="]),
      options
    );
  }

   static deploy<T = Client>(args: { admin: string | Address; registry: string | Address; releases: string | Address; token: string | Address }, options: MethodOptions & Omit<ContractClientOptions, 'contractId'> & { salt?: Uint8Array; address?: string; } & ({ wasmHash: Uint8Array | string; format?: "hex" | "base64"; externalRef?: never; } | { externalRef: ExternalExecutableRef; wasmHash?: never; format?: never; })): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy(args, options);
  }
  public readonly fromJson = {
    pay : this.txFromJson<bigint>,  fund : this.txFromJson<bigint>,  token : this.txFromJson<string>,  earned : this.txFromJson<bigint>,  balance : this.txFromJson<bigint>,  upgrade : this.txFromJson<void>,  registry : this.txFromJson<string>,  releases : this.txFromJson<string>,  total_paid : this.txFromJson<bigint>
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
   * Build a topics filter row for the "RepoFunded" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  repoFundedEventFilter(topicValues?: { repo?: string }): string[] {
    return this.spec.eventTopicFilter("RepoFunded", topicValues);
  }
  /**
   * Build a topics filter row for the "ContributorPaid" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  contributorPaidEventFilter(topicValues?: { repo?: string; contributor?: string | Address }): string[] {
    return this.spec.eventTopicFilter("ContributorPaid", topicValues);
  }
}