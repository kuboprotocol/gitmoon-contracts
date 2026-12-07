

    /**
 * Struct: Release
 */
export interface Release {
  hash: Uint8Array;
  ledger: number;
  publisher: string;
  timestamp: bigint;
  version: string;
}

/**
 * Error Enum: ReleasesError
 */
export const ReleasesError = {
  1 : { message: "VersionExists" },
  2 : { message: "NotFound" },
  3 : { message: "InvalidVersion" },
  4 : { message: "TooManyReleases" }
}

export interface ReleasesError {
  message: string;
}

/**
 * Event: ReleasePublished
 */
export interface ReleasePublishedEvent {
  name: "ReleasePublished";
  data: {
    repo: string;
    version?: string;
    hash?: Uint8Array;
    publisher?: string;
  };
}
    export type ContractEvent = ReleasePublishedEvent;
    