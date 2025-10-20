import {z} from "zod";

export const dbConfigSchema = z.object({
  vendor: z.enum(["mysql", "postgres", "mongo"]),
  host: z.string().min(1, "Host is required"),
  port: z.number().min(1, "Port must be at least 1").max(65535, "Port must be at most 65535"),
  username: z.string().min(1, "Username is required"),
  password: z.string().min(1, "Password is required"),
  schema: z.string().min(1, "Database name is required"),
});
