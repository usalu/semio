# Automatic Collection Status

`repo fleet collect status f4509757c26b` ended with exit 1 and reported that no request with that ID was known to the calling requester. The ID came from the readiness service's automatic disk-pressure collection, not from a request made by this session. This response does not establish whether the service-owned collection completed, failed, or is still running. The worker view still showed an older cancelled collection at the subsequent check.
