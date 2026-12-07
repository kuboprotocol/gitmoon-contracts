

    /**
 * Event: RepoFunded
 */
export interface RepoFundedEvent {
  name: "RepoFunded";
  data: {
    repo: string;
    from?: string;
    amount?: bigint;
    balance?: bigint;
  };
}

/**
 * Error Enum: RewardsError
 */
export const RewardsError = {
  1 : { message: "InvalidAmount" },
  2 : { message: "RepoNotRegistered" },
  3 : { message: "InsufficientBalance" },
  4 : { message: "ReleaseNotPublished" },
  5 : { message: "Reentrancy" },
  6 : { message: "SelfPayment" }
}

export interface RewardsError {
  message: string;
}

/**
 * Event: ContributorPaid
 */
export interface ContributorPaidEvent {
  name: "ContributorPaid";
  data: {
    repo: string;
    contributor: string;
    maintainer?: string;
    version?: string;
    amount?: bigint;
    balance?: bigint;
  };
}
    export type ContractEvent = RepoFundedEvent | ContributorPaidEvent;
    