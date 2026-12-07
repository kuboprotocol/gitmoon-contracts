

    /**
 * Struct: RepoInfo
 */
export interface RepoInfo {
  maintainer: string;
  registered_at: number;
  updated_at: number;
}

/**
 * Error Enum: RegistryError
 */
export const RegistryError = {
  1 : { message: "AlreadyRegistered" },
  2 : { message: "NotRegistered" },
  3 : { message: "NotMaintainer" },
  4 : { message: "InvalidSlug" },
  5 : { message: "SameMaintainer" }
}

export interface RegistryError {
  message: string;
}

/**
 * Event: RepoRegistered
 */
export interface RepoRegisteredEvent {
  name: "RepoRegistered";
  data: {
    repo: string;
    maintainer?: string;
  };
}

/**
 * Event: MaintainerTransferred
 */
export interface MaintainerTransferredEvent {
  name: "MaintainerTransferred";
  data: {
    repo: string;
    from?: string;
    to?: string;
  };
}
    export type ContractEvent = RepoRegisteredEvent | MaintainerTransferredEvent;
    